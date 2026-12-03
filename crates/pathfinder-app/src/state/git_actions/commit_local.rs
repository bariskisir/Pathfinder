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
        self.modal = ActiveModal::DiscardConfirm { paths };
        cx.notify();
    }

    pub fn execute_discard(
        &mut self,
        paths: &[String],
        backup_stash: bool,
        cx: &mut Context<Self>,
    ) {
        let Some((tracked, staged_only, staged_new, untracked, all_paths)) =
            self.active_tab().map(|t| {
                let mut tracked = Vec::new();
                let mut staged_only = Vec::new();
                let mut staged_new = Vec::new();
                let mut untracked = Vec::new();
                for p in paths {
                    match t.status.entries.iter().find(|e| &e.path == p) {
                        Some(e) if e.is_untracked() => untracked.push(p.clone()),
                        Some(e) if e.index == FileChangeKind::Added => {
                            staged_new.push(p.clone());
                        }
                        Some(e) if e.is_staged() && !e.is_unstaged() => {
                            staged_only.push(p.clone());
                        }
                        _ => tracked.push(p.clone()),
                    }
                }
                (tracked, staged_only, staged_new, untracked, paths.to_vec())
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
                if !staged_only.is_empty() {
                    repo.unstage_files(&staged_only)?;
                    repo.discard_files(&staged_only)?;
                }
                if !tracked.is_empty() {
                    repo.discard_files(&tracked)?;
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
