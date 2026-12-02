use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};
use pathfinder_git::{CommitOptions, PushOptions};

impl PathFinderApp {
    /// Asynchronously creates a commit (and optional push) off the UI thread.
    /// Validates message & staged files cleanly before closing any Commit dialog.
    pub fn commit_from_panel(
        &mut self,
        and_push: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let message = self.commit_message_input.read(cx).value().to_string();
        let saved_msg = message.clone();
        let Some((repo, staged_count, opts)) = self.active_tab().map(|t| {
            (
                t.repo.clone(),
                t.status.staged_count(),
                CommitOptions {
                    message,
                    amend: t.commit_amend,
                    signoff: t.commit_signoff,
                    no_verify: t.commit_no_verify,
                    gpg_sign: t.commit_gpg_sign,
                    allow_empty: false,
                },
            )
        }) else {
            return false;
        };

        if opts.message.trim().is_empty() && !opts.amend {
            let msg = self.t("toast.commit_message_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return false;
        }
        if staged_count == 0 && !opts.amend {
            let msg = self.t("toast.no_staged_changes").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return false;
        }

        if self.modal == ActiveModal::CommitDialog {
            self.modal = ActiveModal::None;
        }

        let window_handle = window.window_handle();
        let busy = if and_push {
            self.t("busy.committing_pushing").to_string()
        } else {
            self.t("busy.creating_commit").to_string()
        };
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res: Result<Option<pathfinder_git::GitError>, pathfinder_git::GitError> = cx
                    .background_executor()
                    .spawn(async move {
                        repo.commit(&opts)?;
                        if and_push && let Err(push_err) = repo.push(&PushOptions::default()) {
                            return Ok(Some(push_err));
                        }
                        Ok(None)
                    })
                    .await;

                match res {
                    Ok(push_err) => {
                        let _ = cx.update_window(window_handle, |_, window, cx| {
                            let _ = this.update(cx, |app, cx| {
                                app.settings.record_commit_message(&saved_msg);
                                app.persist_settings();
                                app.commit_message_input
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                                if let Some(t) = app.active_tab_mut() {
                                    t.commit_amend = false;
                                }
                                app.end_job(cx);
                                app.refresh_active_repo_with_recount(true, cx);
                                if let Some(err) = push_err {
                                    app.handle_push_error(None, None, false, false, &err, cx);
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
                            app.end_job(cx);
                            app.notify_toast(ToastKind::Error, err.to_string(), cx);
                        });
                    }
                }
            },
        )
        .detach();
        true
    }
}
