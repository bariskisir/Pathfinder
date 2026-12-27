use crate::git::{CommitOptions, RepoOperationState};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn commit_from_dialog(&mut self, and_push: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.submit_commit(true, and_push, None, window, cx)
    }

    pub(crate) fn submit_commit(
        &mut self,
        dialog: bool,
        and_push: bool,
        strip: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let raw = self.commit_message_input.read(cx).value().to_string();
        let Some(message) = self.prepare_message(&raw, dialog, and_push, strip, cx) else {
            return false;
        };
        let allow = self.settings.allow_modifying_pushed_commits;
        let saved_msg = message.clone();
        let push_opts = self.default_push_options();
        let Some((repo, checked_files, can_finalize_merge, to_stage, excluded_staged, opts)) =
            self.active_tab().map(|t| {
                let checked = &t.commit_checked_files;
                let merge_ready =
                    matches!(t.status.operation, RepoOperationState::Merging) && t.status.conflict_count() == 0;
                let mut to_stage = Vec::new();
                let mut excluded_staged = Vec::new();
                if dialog {
                    for e in &t.status.entries {
                        if checked.contains(&e.path) {
                            if e.is_untracked() || (e.is_unstaged() && !e.is_staged()) {
                                to_stage.push(e.path.clone());
                            }
                        } else if e.is_staged() {
                            excluded_staged.push(e.path.clone());
                            if e.index == crate::git::FileChangeKind::Renamed {
                                excluded_staged.extend(e.orig_path.clone());
                            }
                        }
                    }
                }
                (
                    t.repo.clone(),
                    if dialog { checked.len() } else { t.status.staged_count() },
                    merge_ready,
                    to_stage,
                    excluded_staged,
                    CommitOptions {
                        message,
                        amend: t.commit_amend,
                        signoff: t.commit_signoff,
                        no_verify: t.commit_no_verify,
                        gpg_sign: t.commit_gpg_sign,
                        allow_empty: false,
                    },
                )
            })
        else {
            return false;
        };

        if opts.message.trim().is_empty() && !opts.amend {
            let msg = self.t("toast.commit_message_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return false;
        }
        if can_finalize_merge && !excluded_staged.is_empty() {
            self.notify_toast(ToastKind::Warning, self.t("confirm.merge_all").to_owned(), cx);
            return false;
        }
        if checked_files == 0 && !opts.amend && !can_finalize_merge {
            let msg = self.t("toast.no_staged_changes").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return false;
        }

        self.modal = ActiveModal::None;
        let canonical_root = repo.root().to_path_buf();
        let err_remote = push_opts.remote.clone();
        let err_refspec = push_opts.refspec.clone();
        let err_set_up = push_opts.set_upstream;
        let window_handle = window.window_handle();
        let busy = if and_push {
            self.t("busy.committing_pushing").to_string()
        } else {
            self.t("busy.creating_commit").to_string()
        };
        self.begin_job(busy, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res: Result<Option<crate::git::GitError>, crate::git::GitError> = cx
                .background_executor()
                .spawn(async move {
                    if opts.amend {
                        repo.ensure_rewrite_allowed("HEAD", allow)?;
                    }
                    repo.commit_selection(&opts, &to_stage, &excluded_staged)?;
                    if and_push && let Err(push_err) = repo.push(&push_opts) {
                        return Ok(Some(push_err));
                    }
                    Ok(None)
                })
                .await;

            match res {
                Ok(push_err) => {
                    let _ = cx.update_window(window_handle, |_, window, cx| {
                        let _ = this.update(cx, |app, cx| {
                            if !app.finish_repo_job(origin, cx) {
                                return;
                            }
                            app.settings.record_commit_message(&saved_msg);
                            app.persist_settings();
                            if app.commit_message_input.read(cx).value().as_ref() == raw.as_str() {
                                app.commit_message_input.update(cx, |s, cx| s.set_value("", window, cx));
                            }
                            if let Some(t) =
                                app.tabs.iter_mut().find(|t| t.repo.root() == canonical_root.as_path())
                            {
                                t.commit_amend = false;
                                if dialog {
                                    t.commit_checked_files.clear();
                                }
                            }
                            app.refresh_active_repo_with_recount(true, cx);
                            if let Some(err) = push_err {
                                app.handle_push_error(err_remote, err_refspec, err_set_up, false, &err, cx);
                            } else {
                                let msg = if and_push {
                                    app.t("toast.committed_and_pushed").to_string()
                                } else {
                                    app.t("toast.commit_created").to_string()
                                };
                                app.notify_toast(ToastKind::Success, msg, cx);
                            }
                        });
                    });
                }
                Err(err) => {
                    let _ = this.update(cx, |app, cx| {
                        if !app.finish_repo_job(origin, cx) {
                            return;
                        }
                        app.refresh_active_repo_with_recount(false, cx);
                        app.notify_toast(ToastKind::Error, err.to_string(), cx);
                    });
                }
            }
        })
        .detach();
        true
    }
}
