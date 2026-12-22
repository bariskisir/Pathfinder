use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn fix_line_endings_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let paths = self.selected_files_or_warn(cx);
        if paths.is_empty() {
            return;
        }
        let busy = self.t("busy.fixing_eol").to_string();
        let ok_fmt = self.t("toast.fixed_eol").to_string();
        self.run_async_git_op_message(
            busy,
            ToastKind::Success,
            move |repo| {
                let n = repo.fix_line_endings(&paths)?;
                Ok(ok_fmt.replace("{count}", &n.to_string()))
            },
            cx,
        );
    }

    pub fn open_fix_case_change_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sel) = self
            .active_tab()
            .and_then(|t| t.selected_files.first().cloned())
        else {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        self.open_modal_with_defaults(
            ActiveModal::FixCaseChange { path: sel.clone() },
            ("New case path", &sel),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
    }

    pub fn fix_case_change_async(
        &mut self,
        old_path: String,
        new_path: String,
        cx: &mut Context<Self>,
    ) {
        let busy = self.t("busy.renaming_file").to_string();
        let ok = self.tf("toast.renamed_file", &[("path", &new_path)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.fix_case_change(&old_path, &new_path),
            cx,
        );
    }

    /// Toggles `--assume-unchanged` on selected file(s) based on current index state.
    pub fn toggle_assume_unchanged_selected(&mut self, cx: &mut Context<Self>) {
        self.toggle_index_flag_selected(true, cx);
    }

    /// Toggles `--skip-worktree` on selected file(s) based on current index state.
    pub fn toggle_skip_worktree_selected(&mut self, cx: &mut Context<Self>) {
        self.toggle_index_flag_selected(false, cx);
    }

    fn toggle_index_flag_selected(&mut self, is_assume_unchanged: bool, cx: &mut Context<Self>) {
        self.open_menu = None;
        let paths = self.selected_files_or_warn(cx);
        if paths.is_empty() {
            return;
        }
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let busy = self.t("busy.updating_index_flags").to_string();
        let (msg_on, msg_off) = if is_assume_unchanged {
            (
                self.t("toast.assume_unchanged_on").to_string(),
                self.t("toast.assume_unchanged_off").to_string(),
            )
        } else {
            (
                self.t("toast.skip_worktree_on").to_string(),
                self.t("toast.skip_worktree_off").to_string(),
            )
        };
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let existing = if is_assume_unchanged {
                            repo.list_assume_unchanged().unwrap_or_default()
                        } else {
                            repo.list_skip_worktree().unwrap_or_default()
                        };
                        let all_set = paths.iter().all(|p| existing.contains(p));
                        if is_assume_unchanged {
                            repo.set_assume_unchanged(&paths, !all_set)?;
                        } else {
                            repo.set_skip_worktree(&paths, !all_set)?;
                        }
                        Ok::<bool, pathfinder_git::GitError>(!all_set)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(enabled) => {
                            app.refresh_active_repo_with_recount(false, cx);
                            app.notify_toast(
                                ToastKind::Info,
                                if enabled { msg_on } else { msg_off },
                                cx,
                            );
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn recreate_conflict_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let paths = self.selected_files_or_warn(cx);
        if paths.is_empty() {
            return;
        }
        let busy = self.t("busy.recreating_conflict").to_string();
        let ok = self.t("toast.conflict_recreated").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.recreate_conflict(&paths), cx);
    }

    pub fn mark_conflict_resolved_selected(&mut self, cx: &mut Context<Self>) {
        self.stage_selected_files(cx);
    }

    pub(crate) fn selected_files_or_warn(&mut self, cx: &mut Context<Self>) -> Vec<String> {
        let paths = self
            .active_tab()
            .map(|t| t.selected_files.clone())
            .unwrap_or_default();
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
        }
        paths
    }
}
