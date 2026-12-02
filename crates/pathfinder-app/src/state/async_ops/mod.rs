mod commit;
mod commit_dialog;
mod diff_commit;
mod journal_paging;
mod lazy_modals;
mod log_paging;
mod open_repo;
mod refresh;
mod repo_config;
mod repo_create;

use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};
use pathfinder_git::GitRepository;

/// UI-thread callback invoked after an asynchronous Git operation succeeds.
pub type AsyncSuccessCallback = Box<dyn FnOnce(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

impl PathFinderApp {
    // -------------------------------------------------------------------------
    // Background Job Activity Tracking
    // -------------------------------------------------------------------------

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

    pub fn is_busy(&self) -> bool {
        self.active_jobs > 0
    }

    /// Runs a UI callback on the given window on the next async turn without
    /// conflicting with an active `&mut PathFinderApp` borrow.
    pub fn defer_in_window(
        &self,
        wh: gpui_kit::AnyWindowHandle,
        f: impl FnOnce(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>) + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| f(app, window, cx));
                });
            },
        )
        .detach();
    }

    // -------------------------------------------------------------------------
    // Generic Non-Blocking Git Mutation Execution
    // -------------------------------------------------------------------------

    /// Executes any Git repository command off the UI thread, updating the
    /// bottom activity bar while running and refreshing the repository on finish.
    pub fn run_async_git_op<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        op: F,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> pathfinder_git::GitResult<()> + Send + 'static,
    {
        self.run_async_git_op_with_callback(busy_label, success_msg, op, None, cx);
    }

    /// Variant that runs an optional UI-thread callback after the Git command succeeds.
    pub fn run_async_git_op_with_callback<F>(
        &mut self,
        busy_label: impl Into<String>,
        success_msg: impl Into<String>,
        op: F,
        on_success: Option<AsyncSuccessCallback>,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> pathfinder_git::GitResult<()> + Send + 'static,
    {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let label = busy_label.into();
        let ok_msg = success_msg.into();
        self.begin_job(label, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { op(repo) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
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
                        Err(err) => {
                            app.refresh_active_repo_with_recount(false, cx);
                            app.notify_toast(ToastKind::Error, err.to_string(), cx);
                        }
                    }
                });
            },
        )
        .detach();
    }

    /// Executes a Git command that returns an informational message string on success.
    pub fn run_async_git_op_message<F>(
        &mut self,
        busy_label: impl Into<String>,
        toast_kind: ToastKind,
        op: F,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(GitRepository) -> pathfinder_git::GitResult<String> + Send + 'static,
    {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        self.begin_job(busy_label, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { op(repo) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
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
            },
        )
        .detach();
    }
}
