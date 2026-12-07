use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};
use pathfinder_core::APP_NAME;
use pathfinder_git::{FileChangeKind, StashSaveOptions};

impl PathFinderApp {
    pub fn load_commit_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let tpl = cx
                    .background_executor()
                    .spawn(async move { repo.read_commit_template() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        if let Some(text) = tpl {
                            app.commit_message_input
                                .update(cx, |s, cx| s.set_value(text, window, cx));
                            let msg = app.t("toast.loaded_commit_template").to_string();
                            app.notify_toast(ToastKind::Info, msg, cx);
                        } else {
                            let msg = app.t("toast.no_commit_template").to_string();
                            app.notify_toast(ToastKind::Info, msg, cx);
                        }
                    });
                });
            },
        )
        .detach();
    }

    pub fn toggle_commit_amend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.commit_amend = !tab.commit_amend;
        let amend_now = tab.commit_amend;
        let repo = tab.repo.clone();
        cx.notify();

        if amend_now {
            let canonical_root = repo.root().to_path_buf();
            let wh = window.window_handle();
            cx.spawn(
                async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                    let last_msg = cx
                        .background_executor()
                        .spawn(async move { repo.last_commit_message().ok() })
                        .await;
                    if let Some(msg) = last_msg {
                        let _ = cx.update_window(wh, |_, window, cx| {
                            let _ = this.update(cx, |app, cx| {
                                let still_valid = app.active_tab().is_some_and(|t| {
                                    t.repo.root() == canonical_root.as_path() && t.commit_amend
                                });
                                if still_valid {
                                    app.commit_message_input
                                        .update(cx, |s, cx| s.set_value(msg, window, cx));
                                    cx.notify();
                                }
                            });
                        });
                    }
                },
            )
            .detach();
        }
    }

    /// Opens a confirmation modal before undoing the most recent commit (`git reset --soft HEAD~1`).
    pub fn request_undo_last_commit(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let subject = self
            .active_tab()
            .and_then(|t| {
                t.journal
                    .first()
                    .or_else(|| t.log_graph.first())
                    .map(|r| r.commit.subject.clone())
            })
            .unwrap_or_else(|| "HEAD".to_string());
        self.modal = ActiveModal::UndoLastCommitConfirm { subject };
        cx.notify();
    }

    pub fn undo_last_commit(&mut self, cx: &mut Context<Self>) {
        let busy = self.t("busy.undoing_commit").to_string();
        let ok = self.t("toast.undid_commit").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.undo_last_commit(), cx);
    }

    pub fn confirm_discard_selected(&mut self, cx: &mut Context<Self>) {
        let paths = self
            .active_tab()
            .map(|t| t.selected_files.clone())
            .unwrap_or_default();
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.open_menu = None;
        if !self.settings.confirm_before_discard {
            self.execute_discard(&paths, false, cx);
            return;
        }
        self.discard_revert_to_head = true;
        self.discard_checked_paths = paths.iter().cloned().collect();
        self.modal = ActiveModal::DiscardConfirm { paths };
        cx.notify();
    }

    pub fn execute_discard(
        &mut self,
        paths: &[String],
        backup_stash: bool,
        cx: &mut Context<Self>,
    ) {
        self.execute_discard_with_target(paths, true, backup_stash, cx);
    }

    /// Discards changes for `paths` either back to `HEAD` (clearing staged & unstaged
    /// edits) or back to the `Index` (restoring only working-tree modifications).
    pub fn execute_discard_with_target(
        &mut self,
        paths: &[String],
        revert_to_head: bool,
        backup_stash: bool,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        let Some((tracked_head, tracked_wt, staged_new, untracked, all_paths)) =
            self.active_tab().map(|t| {
                let mut tracked_head = Vec::new();
                let mut tracked_wt = Vec::new();
                let mut staged_new = Vec::new();
                let mut untracked = Vec::new();
                for p in paths {
                    match t.status.entries.iter().find(|e| &e.path == p) {
                        Some(e) if e.is_untracked() => untracked.push(p.clone()),
                        Some(e) if e.index == FileChangeKind::Added => {
                            if revert_to_head {
                                staged_new.push(p.clone());
                            } else if e.is_unstaged() {
                                tracked_wt.push(p.clone());
                            }
                        }
                        Some(e) if revert_to_head && (e.is_staged() || e.is_unstaged()) => {
                            tracked_head.push(p.clone());
                        }
                        Some(e) if !revert_to_head && e.is_unstaged() => {
                            tracked_wt.push(p.clone());
                        }
                        _ => {
                            if revert_to_head {
                                tracked_head.push(p.clone());
                            } else {
                                tracked_wt.push(p.clone());
                            }
                        }
                    }
                }
                (
                    tracked_head,
                    tracked_wt,
                    staged_new,
                    untracked,
                    paths.to_vec(),
                )
            })
        else {
            return;
        };

        self.modal = ActiveModal::None;
        let busy = self.t("busy.discarding_changes").to_string();
        let ok = self.t("toast.discarded_changes").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                if backup_stash {
                    repo.save_stash(&StashSaveOptions {
                        message: Some(format!("{APP_NAME} backup before discard")),
                        include_untracked: true,
                        keep_index: false,
                        paths: all_paths,
                    })?;
                    return Ok(());
                }
                if !staged_new.is_empty() {
                    repo.unstage_files(&staged_new)?;
                    repo.delete_untracked_files(&staged_new)?;
                }
                if !tracked_head.is_empty() {
                    repo.discard_files_to_head(&tracked_head)?;
                }
                if !tracked_wt.is_empty() {
                    repo.discard_files(&tracked_wt)?;
                }
                if !untracked.is_empty() {
                    repo.delete_untracked_files(&untracked)?;
                }
                Ok(())
            },
            cx,
        );
    }
}
