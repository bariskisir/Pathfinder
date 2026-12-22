use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind, ToastMessage};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::{GitError, GitRepository, PushOptions, SshLookupTarget};

impl PathFinderApp {
    /// Builds default push options: auto-publishes local branches without an upstream
    /// using `--set-upstream <remote> <branch>` when a remote is configured.
    pub fn default_push_options(&self) -> PushOptions {
        let Some(tab) = self.active_tab() else {
            return PushOptions::default();
        };
        if tab.status.branch.upstream.is_none()
            && let Some(branch) = tab.status.branch.head_name.clone()
            && let Some(remote) = tab
                .remotes
                .iter()
                .find(|r| r.name == "origin")
                .or_else(|| tab.remotes.first())
                .map(|r| r.name.clone())
        {
            return PushOptions {
                remote: Some(remote),
                refspec: Some(branch),
                set_upstream: true,
                ..Default::default()
            };
        }
        PushOptions::default()
    }

    /// User-triggered Push entry point: opens `PushConfirm` when `confirm_before_push`
    /// is enabled, otherwise runs `push_default` immediately.
    pub fn request_push_default(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        let Some((branch, remote)) = self.active_tab().map(|tab| {
            let branch = tab
                .status
                .branch
                .head_name
                .clone()
                .unwrap_or_else(|| tab.status.branch.display_name());
            let remote = tab
                .status
                .branch
                .upstream
                .as_deref()
                .and_then(|u| u.split_once('/').map(|(r, _)| r.to_string()))
                .or_else(|| {
                    tab.remotes
                        .iter()
                        .find(|r| r.name == "origin")
                        .or_else(|| tab.remotes.first())
                        .map(|r| r.name.clone())
                })
                .unwrap_or_else(|| "origin".to_string());
            (branch, remote)
        }) else {
            return;
        };
        if !self.settings.confirm_before_push {
            self.push_default(cx);
            return;
        }
        self.push_confirm_dont_show = false;
        self.modal = ActiveModal::PushConfirm { branch, remote };
        cx.notify();
    }

    /// Pushes a specific local branch (defaulting to its upstream remote or `origin`).
    pub fn push_branch(&mut self, branch: String, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        let is_current = self
            .active_tab()
            .is_some_and(|tab| tab.status.branch.head_name.as_deref() == Some(branch.as_str()));
        if is_current {
            self.request_push_default(cx);
            return;
        }
        let Some((remote, has_upstream)) = self.active_tab().map(|tab| {
            let upstream_remote = tab
                .branches
                .iter()
                .find(|b| !b.is_remote && b.name == branch)
                .and_then(|b| b.upstream.as_deref())
                .and_then(|u| u.split_once('/').map(|(r, _)| r.to_string()));
            let has_up = upstream_remote.is_some();
            let remote = upstream_remote
                .or_else(|| {
                    tab.remotes
                        .iter()
                        .find(|r| r.name == "origin")
                        .or_else(|| tab.remotes.first())
                        .map(|r| r.name.clone())
                })
                .unwrap_or_else(|| "origin".to_string());
            (remote, has_up)
        }) else {
            return;
        };
        let opts = PushOptions {
            remote: Some(remote),
            refspec: Some(branch),
            set_upstream: !has_upstream,
            force_with_lease: false,
            force: false,
            push_tags: false,
        };
        let ssh_remote = opts.remote.clone();
        self.run_async_remote_git_op(
            self.t("busy.pushing").to_string(),
            self.t("toast.pushed").to_string(),
            SshRemoteHint::push(ssh_remote),
            move |r| r.push(&opts),
            cx,
        );
    }

    pub fn push_default(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let opts = self.default_push_options();
        let err_remote = opts.remote.clone();
        let err_refspec = opts.refspec.clone();
        let err_set_up = opts.set_upstream;
        let busy = self.t("busy.pushing").to_string();
        let ok_msg = self.t("toast.pushed").to_string();
        let repo_for_ssh = repo.clone();
        let ssh_remote = opts.remote.clone();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { repo.push(&opts) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.refresh_active_repo_with_recount(true, cx);
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err(err) => {
                            let target = SshLookupTarget::Repo {
                                repo: repo_for_ssh,
                                remote: ssh_remote,
                                prefer_push_url: true,
                            };
                            if app.try_handle_ssh_host_key_error(
                                &err,
                                target,
                                None,
                                Box::new(PathFinderApp::push_default),
                                cx,
                            ) {
                                return;
                            }
                            app.refresh_active_repo_with_recount(false, cx);
                            app.handle_push_error(
                                err_remote,
                                err_refspec,
                                err_set_up,
                                false,
                                &err,
                                cx,
                            );
                        }
                    }
                });
            },
        )
        .detach();
    }

    /// Inspects a failed non-forced push error; when Git rejected the push as
    /// non-fast-forward / diverged, opens the force-push confirmation modal
    /// (respecting `settings.allow_force_push`) instead of forcing silently.
    pub fn handle_push_error(
        &mut self,
        remote: Option<String>,
        refspec: Option<String>,
        set_upstream: bool,
        push_tags: bool,
        err: &GitError,
        cx: &mut Context<Self>,
    ) {
        if GitRepository::is_non_fast_forward_push_error(err) {
            let details = match err {
                GitError::CommandFailed { stderr, .. } if !stderr.trim().is_empty() => {
                    stderr.trim().to_string()
                }
                GitError::CommandFailed { .. }
                | GitError::NotARepository(_)
                | GitError::ConflictDetected(_)
                | GitError::InvalidPatch(_)
                | GitError::ParseError(_)
                | GitError::InvalidInput(_)
                | GitError::Io(_)
                | GitError::Watcher(_)
                | GitError::TimedOut { .. } => err.to_string(),
            };
            self.open_force_push_confirm(remote, refspec, set_upstream, push_tags, details, cx);
        } else {
            self.notify_toast(ToastKind::Error, err.to_string(), cx);
        }
    }

    /// Inspects raw `git push` stderr (used by push handlers and tests) and
    /// opens the force-push confirmation popup when non-fast-forward rejection
    /// is detected.
    pub fn handle_push_rejection_stderr(
        &mut self,
        remote: Option<String>,
        refspec: Option<String>,
        set_upstream: bool,
        push_tags: bool,
        stderr: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        if GitRepository::is_non_fast_forward_stderr(stderr) {
            self.open_force_push_confirm(
                remote,
                refspec,
                set_upstream,
                push_tags,
                stderr.trim().to_string(),
                cx,
            );
            true
        } else {
            self.notify_toast(ToastKind::Error, stderr.trim().to_string(), cx);
            false
        }
    }

    pub(crate) fn open_force_push_confirm(
        &mut self,
        remote: Option<String>,
        refspec: Option<String>,
        set_upstream: bool,
        push_tags: bool,
        details: String,
        cx: &mut Context<Self>,
    ) {
        let branch = refspec
            .as_deref()
            .and_then(|rs| rs.rsplit(':').next())
            .map(|b| b.trim_start_matches("refs/heads/").to_string())
            .filter(|b| !b.is_empty())
            .or_else(|| self.active_tab().map(|t| t.status.branch.display_name()))
            .unwrap_or_else(|| "HEAD".to_string());
        self.toast = Some(ToastMessage {
            kind: ToastKind::Warning,
            text: self.t("push.rejected_status").to_string(),
        });
        self.modal = ActiveModal::ForcePushConfirm {
            branch,
            remote,
            refspec,
            set_upstream,
            push_tags,
            details,
        };
        cx.notify();
    }

    /// Executes `git push --force-with-lease` after explicit user confirmation.
    /// Never runs if `settings.allow_force_push` is disabled.
    pub fn execute_force_push_with_lease(
        &mut self,
        remote: Option<String>,
        refspec: Option<String>,
        set_upstream: bool,
        push_tags: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.settings.allow_force_push {
            return;
        }
        self.modal = ActiveModal::None;
        let ssh_remote = remote.clone();
        let opts = PushOptions {
            remote,
            refspec,
            set_upstream,
            force_with_lease: true,
            force: false,
            push_tags,
        };
        self.run_async_remote_git_op(
            self.t("busy.pushing").to_string(),
            self.t("toast.pushed").to_string(),
            SshRemoteHint::push(ssh_remote),
            move |repo| repo.push(&opts),
            cx,
        );
    }
}
