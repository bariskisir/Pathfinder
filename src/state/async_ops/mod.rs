mod config;
mod history;
mod lazy_modals;
mod open_repo;
mod refresh;
mod repo_create;
mod ssh_host;

use crate::git::GitRepository;
use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

pub use history::DiffExpandTarget;
pub use ssh_host::{PendingSshRetry, SshRemoteHint};

pub type AsyncSuccessCallback = Box<dyn FnOnce(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

impl PathFinderApp {
    pub fn begin_job(&mut self, label: impl Into<String>, cx: &mut Context<Self>) {
        self.active_jobs = self.active_jobs.saturating_add(1);
        self.busy_label = Some(label.into());
        cx.notify();
    }

    pub fn end_job(&mut self, cx: &mut Context<Self>) {
        self.active_jobs = self.active_jobs.saturating_sub(1);
        if self.active_jobs == 0 {
            self.busy_label = None;
        }
        cx.notify();
    }

    pub fn defer_in_window(
        &self,
        wh: gpui_kit::AnyWindowHandle,
        f: impl FnOnce(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>) + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let _ = cx.update_window(wh, |_, window, cx| {
                let _ = this.update(cx, |app, cx| f(app, window, cx));
            });
        })
        .detach();
    }

    pub fn run_async_git_op<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        op: F,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> crate::git::GitResult<()> + Send + 'static,
    {
        self.run_async_git_op_with_callback(busy_label, success_msg, op, None, cx);
    }

    pub fn run_async_git_op_with_callback<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        op: F,
        on_success: Option<AsyncSuccessCallback>,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> crate::git::GitResult<()> + Send + 'static,
    {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let label = busy_label.into();
        let ok_msg = success_msg.into();
        self.begin_job(label, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let repo_for_check = repo.clone();
                    match op(repo) {
                        Ok(()) => Ok(()),
                        Err(err) => {
                            let conflict_path = if matches!(err, crate::git::GitError::ConflictDetected(_)) {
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
                        if !ok_msg.is_empty() {
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                    }
                    Err((err, conflict_path)) => {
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

    pub fn run_async_git_op_message<F>(
        &mut self,
        busy_label: impl Into<String>,
        toast_kind: ToastKind,
        op: F,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> crate::git::GitResult<String> + Send + 'static,
    {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        self.begin_job(busy_label, cx);

        let origin = self.active_session();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx.background_executor().spawn(async move { op(repo) }).await;
            let _ = this.update(cx, |app, cx| {
                if !app.finish_repo_job(origin, cx) {
                    return;
                }
                match res {
                    Ok(msg) => {
                        app.refresh_active_repo_with_recount(true, cx);
                        let trimmed = msg.trim();
                        if !trimmed.is_empty() {
                            app.notify_toast(toast_kind, trimmed.to_string(), cx);
                        }
                    }
                    Err(err) => {
                        app.refresh_active_repo_with_recount(false, cx);
                        app.notify_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
            });
        })
        .detach();
    }
}
