use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::RebaseAction;

impl PathFinderApp {
    /// Picks a sensible base commit for Interactive Rebase from either Journal or LogGraph,
    /// falling back to `"--root"` when history is short or starts at the root commit.
    pub fn default_interactive_rebase_base(&self) -> String {
        let Some(tab) = self.active_tab() else {
            return "--root".to_string();
        };
        if !tab.journal.is_empty() {
            let idx = tab.journal.len().saturating_sub(1).min(5);
            if let Some(row) = tab.journal.get(idx) {
                return if row.commit.parents.is_empty() {
                    "--root".to_string()
                } else {
                    row.commit.hash.clone()
                };
            }
        }
        if !tab.log_commits.is_empty() {
            let idx = tab.log_commits.len().saturating_sub(1).min(5);
            if let Some(c) = tab.log_commits.get(idx) {
                return if c.parents.is_empty() {
                    "--root".to_string()
                } else {
                    c.hash.clone()
                };
            }
        }
        "--root".to_string()
    }

    pub fn open_interactive_rebase(&mut self, base_ref: String, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let br = base_ref.clone();
        let busy = self.t("busy.preparing_rebase").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { repo.prepare_interactive_rebase(&br) })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(items) => {
                            if items.is_empty() {
                                let msg = app.t("toast.no_commits_to_rebase").to_string();
                                app.notify_toast(ToastKind::Info, msg, cx);
                                return;
                            }
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                                tab.special_view = ActiveSpecialView::InteractiveRebase {
                                    base_ref,
                                    items,
                                    selected_idx: Some(0),
                                };
                            }
                            cx.notify();
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn set_rebase_action(&mut self, idx: usize, action: RebaseAction, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::InteractiveRebase { items, .. } = &mut tab.special_view
            && let Some(item) = items.get_mut(idx)
        {
            item.action = action;
        }
        cx.notify();
    }

    pub fn set_rebase_custom_message(
        &mut self,
        idx: usize,
        message: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::InteractiveRebase { items, .. } = &mut tab.special_view
            && let Some(item) = items.get_mut(idx)
        {
            let trimmed = message.trim().to_string();
            item.new_message = (!trimmed.is_empty()).then_some(trimmed);
        }
        cx.notify();
    }

    pub fn move_rebase_item(&mut self, idx: usize, delta: isize, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::InteractiveRebase {
                items,
                selected_idx,
                ..
            } = &mut tab.special_view
        {
            let target = idx as isize + delta;
            if target >= 0 && (target as usize) < items.len() {
                items.swap(idx, target as usize);
                *selected_idx = Some(target as usize);
            }
        }
        cx.notify();
    }

    pub fn execute_interactive_rebase(&mut self, cx: &mut Context<Self>) {
        let Some((base_ref, items)) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::InteractiveRebase {
                base_ref, items, ..
            } = &t.special_view
            {
                Some((base_ref.clone(), items.clone()))
            } else {
                None
            }
        }) else {
            return;
        };

        let busy = self.t("busy.executing_rebase").to_string();
        let ok = self.t("toast.rebase_completed").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.execute_interactive_rebase(&base_ref, &items, true),
            Some(Box::new(|app, _| {
                if let Some(tab) = app.active_tab_mut() {
                    tab.special_view = ActiveSpecialView::None;
                }
            })),
            cx,
        );
    }
}
