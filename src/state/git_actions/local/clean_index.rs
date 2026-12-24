use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub(crate) fn dismiss_clean_dialog(&mut self) {
        if matches!(self.modal, ActiveModal::CleanWorkingTree { .. }) {
            self.modal = ActiveModal::None;
        }
    }

    pub fn open_clean_dialog(&mut self, include_dirs: bool, include_ignored: bool, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(tab) = self.active_tab() else {
            return;
        };
        let origin = tab.session_id;
        let repo = tab.repo.clone();
        let request = uuid::Uuid::new_v4();
        self.modal =
            ActiveModal::CleanWorkingTree { origin, request, include_dirs, include_ignored, preview: None };
        self.begin_job(self.t("busy.scanning_untracked").to_string(), cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let result = cx
                .background_executor()
                .spawn(async move { repo.clean_preview(include_dirs, include_ignored) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                if !matches!(app.modal, ActiveModal::CleanWorkingTree {request: id, ..} if id == request) {
                    return;
                }
                app.modal = ActiveModal::None;
                if app.active_session() != Some(origin) {
                    return;
                }
                match result {
                    Ok(preview) => {
                        app.modal = ActiveModal::CleanWorkingTree {
                            origin,
                            request,
                            include_dirs,
                            include_ignored,
                            preview: Some(preview),
                        }
                    }
                    Err(err) => app.notify_toast(ToastKind::Error, err.to_string(), cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn execute_clean(&mut self, request: uuid::Uuid, cx: &mut Context<Self>) {
        let ActiveModal::CleanWorkingTree {
            origin,
            request: id,
            include_dirs,
            include_ignored,
            preview: Some(preview),
        } = &self.modal
        else {
            return;
        };
        if *id != request || self.active_session() != Some(*origin) || preview.is_empty() {
            return;
        }
        let (dirs, ignored, paths) = (*include_dirs, *include_ignored, preview.clone());
        self.modal = ActiveModal::None;
        let busy = self.t("busy.cleaning_files").to_string();
        let ok = self.t("toast.cleaned_files").to_string();
        let stale = self.t("clean.changed").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                if !repo.clean_working_tree(dirs, ignored, &paths)? {
                    return Err(crate::git::GitError::InvalidInput(stale));
                }
                Ok(())
            },
            cx,
        );
    }

    pub fn set_assume_unchanged_selected(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let Some(paths) = self.active_tab().map(|t| t.selected_files.clone()) else {
            return;
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let msg = if enabled {
            self.t("toast.assume_unchanged_set").to_string()
        } else {
            self.t("toast.assume_unchanged_cleared").to_string()
        };
        self.run_async_git_op(
            self.t("busy.updating_index").to_string(),
            msg,
            move |repo| repo.set_assume_unchanged(&paths, enabled),
            cx,
        );
    }

    pub fn set_skip_worktree_selected(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let Some(paths) = self.active_tab().map(|t| t.selected_files.clone()) else {
            return;
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let msg = if enabled {
            self.t("toast.skip_worktree_set").to_string()
        } else {
            self.t("toast.skip_worktree_cleared").to_string()
        };
        self.run_async_git_op(
            self.t("busy.updating_index").to_string(),
            msg,
            move |repo| repo.set_skip_worktree(&paths, enabled),
            cx,
        );
    }

    pub fn remove_selected_from_index(&mut self, cx: &mut Context<Self>) {
        let Some(paths) = self.active_tab().map(|t| t.selected_files.clone()) else {
            return;
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.run_async_git_op(
            self.t("busy.updating_index").to_string(),
            self.t("toast.removed_from_index").to_string(),
            move |repo| repo.remove_from_index(&paths),
            cx,
        );
    }
}
