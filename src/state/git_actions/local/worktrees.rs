use crate::state::{ActiveModal, PathFinderApp, ToastKind, types::WorktreeAction};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};
use std::path::PathBuf;

impl PathFinderApp {
    pub fn open_worktrees_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.load_worktree_dialog(WorktreeAction::Manage, window, cx);
    }
    pub(crate) fn open_add_worktree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.load_worktree_dialog(WorktreeAction::Add, window, cx);
    }
    pub(crate) fn open_remove_worktree(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.load_worktree_dialog(WorktreeAction::Remove(path), window, cx);
    }
    pub(crate) fn open_prune_worktrees(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.load_worktree_dialog(WorktreeAction::Prune, window, cx);
    }

    fn load_worktree_dialog(&mut self, action: WorktreeAction, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else { return };
        let repo = tab.repo.clone();
        let origin = tab.session_id;
        let request = uuid::Uuid::new_v4();
        let add = action == WorktreeAction::Add;
        self.open_modal(
            ActiveModal::WorktreeDialog { action, origin, request, loading: true },
            &["", "", if add { "" } else { "HEAD" }],
            window,
            cx,
        );
        self.begin_job(self.t("busy.loading_worktrees").to_owned(), cx);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let trees = repo.list_worktrees()?;
                    let branches = if add { Some(repo.list_branches()?) } else { None };
                    Ok::<_, crate::git::GitError>((trees, branches))
                })
                .await;
            let _ = this.update(cx, |a, cx| {
                a.end_job(cx);
                if !matches!(a.modal,ActiveModal::WorktreeDialog{request:r,..} if r==request) {
                    return;
                }
                if a.active_session() != Some(origin) {
                    a.modal = ActiveModal::None;
                    cx.notify();
                    return;
                }
                match result {
                    Ok((trees, branches)) => {
                        if let Some(tab) = a.active_tab_mut() {
                            tab.worktrees = trees;
                            if let Some(branches) = branches {
                                tab.branches = std::rc::Rc::new(branches);
                            }
                        }
                        if let ActiveModal::WorktreeDialog { action, loading, .. } = &mut a.modal {
                            *loading = false;
                            if *action == WorktreeAction::Manage {
                                a.modal = ActiveModal::WorktreesManager;
                            }
                        }
                    }
                    Err(err) => {
                        a.modal = ActiveModal::None;
                        a.notify_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn available_worktree_branches(&self) -> Vec<String> {
        let Some(tab) = self.active_tab() else { return vec![] };
        let occupied: std::collections::HashSet<_> =
            tab.worktrees.iter().filter_map(|w| w.branch.as_deref()).collect();
        let mut names: Vec<_> = tab
            .branches
            .iter()
            .filter(|b| !b.is_remote && !b.is_current && !occupied.contains(b.name.as_str()))
            .map(|b| b.name.clone())
            .collect();
        names.sort();
        names
    }

    pub(crate) fn removable_worktrees(&self) -> Vec<PathBuf> {
        let Some(tab) = self.active_tab() else { return vec![] };
        crate::state::linked_worktrees(&tab.worktrees)
            .filter(|w| !w.is_locked && w.path != tab.repo.root())
            .map(|w| w.path.clone())
            .collect()
    }

    pub(crate) fn submit_worktree_dialog(&mut self, cx: &mut Context<Self>) {
        let ActiveModal::WorktreeDialog { action, origin, loading: false, .. } = &self.modal else { return };
        if self.active_session() != Some(*origin) {
            return;
        }
        match action {
            WorktreeAction::Add => {
                let path = self.modal_input_1.read(cx).value().trim().to_owned();
                let name = self.modal_input_3.read(cx).value().to_string();
                if path.is_empty() || !self.available_worktree_branches().contains(&name) {
                    self.notify_toast(ToastKind::Warning, self.t("toast.fields_required").to_string(), cx);
                    return;
                }
                self.modal = ActiveModal::None;
                self.run_async_git_op(
                    self.t("busy.adding_worktree").to_owned(),
                    self.t("toast.added_worktree").to_owned(),
                    move |repo| repo.add_worktree(std::path::Path::new(&path), &name, None),
                    cx,
                );
            }
            WorktreeAction::Remove(Some(path)) if self.removable_worktrees().contains(path) => {
                let path = path.clone();
                self.modal = ActiveModal::None;
                self.run_async_git_op(
                    self.t("busy.removing_worktree").to_owned(),
                    self.t("toast.removed_worktree").to_owned(),
                    move |repo| repo.remove_worktree(&path, false),
                    cx,
                );
            }
            WorktreeAction::Prune => {
                self.modal = ActiveModal::None;
                self.run_async_git_op(
                    self.t("busy.pruning_worktrees").to_owned(),
                    self.t("toast.worktrees_pruned").to_owned(),
                    |repo| repo.prune_worktrees(),
                    cx,
                );
            }
            _ => {}
        }
    }
}
