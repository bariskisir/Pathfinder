use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_core::SyncOrder;
use pathfinder_git::{GitError, PullOptions, PushOptions, SshLookupTarget};

impl PathFinderApp {
    pub fn sync_repo(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let mode = Some(self.default_pull_mode());
        let autostash = self.settings.pull_autostash;
        let prune = self.settings.fetch_prune;
        let sync_order = self.settings.sync_order;
        let push_opts = self.default_push_options();
        let err_remote = push_opts.remote.clone();
        let err_refspec = push_opts.refspec.clone();
        let err_set_up = push_opts.set_upstream;
        let busy = self.t("busy.syncing").to_string();
        let ok_msg = self.t("toast.synced").to_string();
        let repo_for_ssh = repo.clone();
        let ssh_push_remote = push_opts.remote.clone();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let pull_opts = PullOptions {
                            mode,
                            autostash,
                            prune,
                            ..Default::default()
                        };
                        match sync_order {
                            SyncOrder::PushThenPull => {
                                repo.push(&push_opts).map_err(|e| (true, e, None))?;
                                if let Err(e) = repo.pull(&pull_opts) {
                                    let cpath = matches!(e, GitError::ConflictDetected(_))
                                        .then(|| repo.status(false).ok())
                                        .flatten()
                                        .and_then(|s| s.conflict_paths().into_iter().next());
                                    return Err((false, e, cpath));
                                }
                                Ok(())
                            }
                            SyncOrder::PullThenPush => {
                                if let Err(e) = repo.pull(&pull_opts) {
                                    let cpath = matches!(e, GitError::ConflictDetected(_))
                                        .then(|| repo.status(false).ok())
                                        .flatten()
                                        .and_then(|s| s.conflict_paths().into_iter().next());
                                    return Err((false, e, cpath));
                                }
                                repo.push(&push_opts).map_err(|e| (true, e, None))
                            }
                        }
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.refresh_active_repo_with_recount(true, cx);
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err((is_push_err, err, conflict_path)) => {
                            let target = SshLookupTarget::Repo {
                                repo: repo_for_ssh,
                                remote: if is_push_err { ssh_push_remote } else { None },
                                prefer_push_url: is_push_err,
                            };
                            if app.try_handle_ssh_host_key_error(
                                &err,
                                target,
                                None,
                                Box::new(PathFinderApp::sync_repo),
                                cx,
                            ) {
                                return;
                            }
                            app.refresh_active_repo_with_recount(false, cx);
                            if is_push_err {
                                app.handle_push_error(
                                    err_remote,
                                    err_refspec,
                                    err_set_up,
                                    false,
                                    &err,
                                    cx,
                                );
                            } else if let Some(path) = conflict_path {
                                let msg = app.t("toast.conflict_detected").to_string();
                                app.notify_toast(ToastKind::Warning, msg, cx);
                                app.open_conflict_solver(Some(path), cx);
                            } else {
                                app.notify_toast(ToastKind::Error, err.to_string(), cx);
                            }
                        }
                    }
                });
            },
        )
        .detach();
    }

    pub fn push_to_async(
        &mut self,
        remote: String,
        refspec: Option<String>,
        set_upstream: bool,
        force_requested: bool,
        push_tags: bool,
        cx: &mut Context<Self>,
    ) {
        if remote.trim().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        if force_requested {
            let details = self.t("push.rejected_status").to_string();
            self.open_force_push_confirm(
                Some(remote),
                refspec,
                set_upstream,
                push_tags,
                details,
                cx,
            );
            return;
        }
        self.modal = ActiveModal::None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let opts = PushOptions {
            remote: Some(remote.clone()),
            refspec: refspec.clone(),
            set_upstream,
            force_with_lease: false,
            force: false,
            push_tags,
        };
        let repo_for_ssh = repo.clone();
        let busy = self.t("busy.pushing").to_string();
        let ok = self.t("toast.pushed").to_string();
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
                            app.notify_toast(ToastKind::Success, ok, cx);
                        }
                        Err(err) => {
                            let target = SshLookupTarget::Repo {
                                repo: repo_for_ssh,
                                remote: Some(remote.clone()),
                                prefer_push_url: true,
                            };
                            let retry_remote = remote.clone();
                            let retry_refspec = refspec.clone();
                            if app.try_handle_ssh_host_key_error(
                                &err,
                                target,
                                None,
                                Box::new(move |app, cx| {
                                    app.push_to_async(
                                        retry_remote,
                                        retry_refspec,
                                        set_upstream,
                                        false,
                                        push_tags,
                                        cx,
                                    );
                                }),
                                cx,
                            ) {
                                return;
                            }
                            app.refresh_active_repo_with_recount(false, cx);
                            app.handle_push_error(
                                Some(remote),
                                refspec,
                                set_upstream,
                                push_tags,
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

    pub fn push_up_to_commit_async(
        &mut self,
        remote: String,
        hash: String,
        target_branch: String,
        force_with_lease: bool,
        cx: &mut Context<Self>,
    ) {
        if remote.trim().is_empty() || target_branch.trim().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let refspec = format!("{hash}:refs/heads/{target_branch}");
        if force_with_lease {
            let details = self.t("push.rejected_status").to_string();
            self.open_force_push_confirm(Some(remote), Some(refspec), false, false, details, cx);
            return;
        }
        self.push_to_async(remote, Some(refspec), false, false, false, cx);
    }

    pub fn push_tag_to_origin(&mut self, name: &str, cx: &mut Context<Self>) {
        let remote = self
            .active_tab()
            .and_then(|t| t.remotes.first().map(|r| r.name.clone()))
            .unwrap_or_else(|| "origin".to_string());
        let tag = name.to_string();
        let busy = self.tf("busy.pushing_tag", &[("name", &tag)]);
        let ok = self.tf("toast.pushed_tag", &[("name", &tag), ("remote", &remote)]);
        let ssh_remote = Some(remote.clone());
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::push(ssh_remote),
            move |repo| repo.push_tag(&remote, &tag),
            cx,
        );
    }

    pub fn unset_upstream_branch(&mut self, branch: &str, cx: &mut Context<Self>) {
        let br = branch.to_string();
        let busy = self.t("busy.updating_upstream").to_string();
        let ok = self.tf("toast.unset_upstream", &[("branch", &br)]);
        self.run_async_git_op(busy, ok, move |repo| repo.unset_upstream(&br), cx);
    }

    pub fn delete_remote_tag(&mut self, remote: &str, name: &str, cx: &mut Context<Self>) {
        let r = remote.to_string();
        let tag = name.to_string();
        let busy = self.tf("busy.deleting_remote_tag", &[("name", &tag)]);
        let ok = self.tf(
            "toast.deleted_remote_tag",
            &[("name", &tag), ("remote", &r)],
        );
        let ssh_remote = Some(r.clone());
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::push(ssh_remote),
            move |repo| repo.delete_remote_tag(&r, &tag),
            cx,
        );
    }
}
