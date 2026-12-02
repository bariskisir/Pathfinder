use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub fn open_clean_dialog(
        &mut self,
        include_dirs: bool,
        include_ignored: bool,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let busy = self.t("busy.scanning_untracked").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let preview = cx
                    .background_executor()
                    .spawn(async move {
                        repo.clean_preview(include_dirs, include_ignored)
                            .unwrap_or_default()
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    app.modal = ActiveModal::CleanWorkingTree {
                        include_dirs,
                        include_ignored,
                        preview,
                    };
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub fn execute_clean(
        &mut self,
        include_dirs: bool,
        include_ignored: bool,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        let busy = self.t("busy.cleaning_files").to_string();
        let ok = self.t("toast.cleaned_files").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.clean_working_tree(include_dirs, include_ignored),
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
