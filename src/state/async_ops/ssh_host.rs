use crate::git::{
    GitError, GitRepository, GitResult, SshHostVerificationPrompt, SshLookupTarget, accept_ssh_host_key,
    probe_ssh_host_verification, ssh_host_key_error_stderr,
};
use crate::state::AsyncSuccessCallback;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::sync::Arc;

pub type PendingSshRetry = Box<dyn FnOnce(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

#[derive(Debug, Clone, Default)]
pub struct SshRemoteHint {
    pub remote: Option<String>,
    pub prefer_push_url: bool,
}

impl SshRemoteHint {
    pub fn fetch(remote: Option<String>) -> Self {
        Self { remote, prefer_push_url: false }
    }

    pub fn push(remote: Option<String>) -> Self {
        Self { remote, prefer_push_url: true }
    }
}

type SharedRemoteGitOp = Arc<dyn Fn(GitRepository) -> GitResult<()> + Send + Sync>;

impl PathFinderApp {
    pub fn open_ssh_host_verification_modal(
        &mut self,
        prompt: SshHostVerificationPrompt,
        return_modal: Option<ActiveModal>,
        retry: Option<PendingSshRetry>,
        cx: &mut Context<Self>,
    ) {
        self.pending_ssh_return_modal = return_modal;
        self.pending_ssh_retry = retry;
        self.modal = ActiveModal::SshHostVerify(prompt);
        cx.notify();
    }

    pub(crate) fn try_handle_ssh_host_key_error(
        &mut self,
        err: &GitError,
        target: SshLookupTarget,
        return_modal: Option<ActiveModal>,
        retry: PendingSshRetry,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(stderr) = ssh_host_key_error_stderr(err) else {
            return false;
        };
        let stderr_owned = stderr.to_string();
        let original_err = err.to_string();
        let runner = self.runner.clone();
        let busy = self.t("busy.verifying_ssh_host").to_string();
        self.begin_job(busy, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let probe_res = cx
                .background_executor()
                .spawn(async move { probe_ssh_host_verification(&target, &stderr_owned, &runner) })
                .await;

            let _ = this.update(cx, |app, cx| {
                if !app.finish_repo_job(origin, cx) {
                    return;
                }
                match probe_res {
                    Ok(prompt) => {
                        app.open_ssh_host_verification_modal(prompt, return_modal, Some(retry), cx);
                    }
                    Err(probe_err) => {
                        tracing::warn!(
                            err = %probe_err,
                            "ssh host key probe failed; surfacing original git error"
                        );
                        if let Some(prev) = return_modal {
                            app.modal = prev;
                        }
                        app.notify_toast(ToastKind::Error, original_err, cx);
                    }
                }
            });
        })
        .detach();

        true
    }

    pub fn accept_ssh_host_verification(&mut self, prompt: SshHostVerificationPrompt, cx: &mut Context<Self>) {
        let retry = self.pending_ssh_retry.take();
        let return_modal = self.pending_ssh_return_modal.take();
        self.modal = return_modal.unwrap_or(ActiveModal::None);

        let runner = self.runner.clone();
        let server = prompt.server_display.clone();
        let busy = self.tf("busy.saving_ssh_host", &[("server", &server)]);
        self.begin_job(busy, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx.background_executor().spawn(async move { accept_ssh_host_key(&prompt, &runner) }).await;

            let _ = this.update(cx, |app, cx| {
                if !app.finish_repo_job(origin, cx) {
                    return;
                }
                match res {
                    Ok(()) => {
                        if let Some(cb) = retry {
                            cb(app, cx);
                        } else {
                            let msg = app.tf("toast.ssh_host_accepted", &[("server", &server)]);
                            app.notify_toast(ToastKind::Success, msg, cx);
                        }
                    }
                    Err(err) => {
                        app.notify_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
            });
        })
        .detach();
    }

    pub fn reject_ssh_host_verification(&mut self, cx: &mut Context<Self>) {
        self.pending_ssh_retry = None;
        let return_modal = self.pending_ssh_return_modal.take();
        let rejected_msg = self.t("toast.ssh_host_rejected").to_string();
        match return_modal {
            Some(ActiveModal::CloneRepo(mut st)) => {
                st.probe_status = Some((false, rejected_msg));
                self.modal = ActiveModal::CloneRepo(st);
                cx.notify();
            }
            Some(ActiveModal::ManageRemotes { editing_remote, fetch_after_add, .. }) => {
                self.modal = ActiveModal::ManageRemotes {
                    editing_remote,
                    fetch_after_add,
                    test_status: Some((false, rejected_msg)),
                };
                cx.notify();
            }
            Some(other) => {
                self.modal = other;
                self.notify_toast(ToastKind::Warning, rejected_msg, cx);
            }
            None => {
                self.modal = ActiveModal::None;
                self.notify_toast(ToastKind::Warning, rejected_msg, cx);
            }
        }
    }

    pub fn run_async_remote_git_op<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        ssh_hint: SshRemoteHint,
        op: F,
        cx: &mut Context<Self>,
    ) where
        F: Fn(GitRepository) -> GitResult<()> + Send + Sync + 'static,
    {
        self.run_async_remote_git_op_arc(busy_label.into(), success_msg.into(), ssh_hint, Arc::new(op), None, cx);
    }

    pub fn run_async_remote_git_op_with_callback<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        ssh_hint: SshRemoteHint,
        op: F,
        on_success: Option<AsyncSuccessCallback>,
        cx: &mut Context<Self>,
    ) where
        F: Fn(GitRepository) -> GitResult<()> + Send + Sync + 'static,
    {
        self.run_async_remote_git_op_arc(
            busy_label.into(),
            success_msg.into(),
            ssh_hint,
            Arc::new(op),
            on_success,
            cx,
        );
    }

    fn run_async_remote_git_op_arc(
        &mut self,
        busy_label: String,
        success_msg: String,
        ssh_hint: SshRemoteHint,
        op: SharedRemoteGitOp,
        on_success: Option<AsyncSuccessCallback>,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let repo_for_ssh = repo.clone();
        let op_for_bg = Arc::clone(&op);
        let busy_for_retry = busy_label.clone();
        self.begin_job(busy_label, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let repo_for_check = repo.clone();
                    match op_for_bg(repo) {
                        Ok(()) => Ok(()),
                        Err(err) => {
                            let conflict_path = if matches!(err, GitError::ConflictDetected(_)) {
                                repo_for_check
                                    .status(false)
                                    .ok()
                                    .and_then(|s| s.conflict_paths().into_iter().next())
                            } else {
                                None
                            };
                            Err((err, conflict_path))
                        }
                    }
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if !app.finish_repo_job(origin, cx) {
                    return;
                }
                match res {
                    Ok(()) => {
                        if let Some(cb) = on_success {
                            cb(app, cx);
                        }
                        app.refresh_active_repo_with_recount(true, cx);
                        if !success_msg.is_empty() {
                            app.notify_toast(ToastKind::Success, success_msg, cx);
                        }
                    }
                    Err((err, conflict_path)) => {
                        let target = SshLookupTarget::Repo {
                            repo: repo_for_ssh,
                            remote: ssh_hint.remote.clone(),
                            prefer_push_url: ssh_hint.prefer_push_url,
                        };
                        let handled = app.try_handle_ssh_host_key_error(
                            &err,
                            target,
                            None,
                            Box::new(move |app, cx| {
                                app.run_async_remote_git_op_arc(
                                    busy_for_retry,
                                    success_msg,
                                    ssh_hint,
                                    op,
                                    on_success,
                                    cx,
                                );
                            }),
                            cx,
                        );
                        if handled {
                            return;
                        }
                        app.refresh_active_repo_with_recount(false, cx);
                        if let Some(path) = conflict_path {
                            let msg = app.t("toast.conflict_detected").to_string();
                            app.notify_toast(ToastKind::Warning, msg, cx);
                            app.open_conflict_solver(Some(path), cx);
                        } else {
                            app.notify_toast(ToastKind::Error, err.to_string(), cx);
                        }
                    }
                }
            });
        })
        .detach();
    }
}
