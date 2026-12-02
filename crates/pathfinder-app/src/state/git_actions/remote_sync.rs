use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::{PullOptions, PushOptions};

impl PathFinderApp {
    pub fn sync_repo(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let mode = Some(self.default_pull_mode());
        let autostash = self.settings.pull_autostash;
        let prune = self.settings.fetch_prune;
        let busy = self.t("busy.syncing").to_string();
        let ok_msg = self.t("toast.synced").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        repo.pull(&PullOptions {
                            mode,
                            autostash,
                            prune,
                            ..Default::default()
                        })
                        .map_err(|e| (false, e))?;
                        repo.push(&PushOptions::default()).map_err(|e| (true, e))
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.refresh_active_repo_with_recount(true, cx);
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err((is_push_err, err)) => {
                            app.refresh_active_repo_with_recount(false, cx);
                            if is_push_err {
                                app.handle_push_error(None, None, false, false, &err, cx);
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
        self.modal = ActiveModal::None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let busy = self.t("busy.pushing").to_string();
        let ok = self.t("toast.pushed").to_string();
        let r_bg = remote.clone();
        let h_bg = hash.clone();
        let br_bg = target_branch.clone();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res =
                    cx.background_executor()
                        .spawn(async move {
                            repo.push_up_to_commit(&r_bg, &h_bg, &br_bg, force_with_lease)
                        })
                        .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.refresh_active_repo_with_recount(true, cx);
                            app.notify_toast(ToastKind::Success, ok, cx);
                        }
                        Err(err) => {
                            app.refresh_active_repo_with_recount(false, cx);
                            if !force_with_lease {
                                app.handle_push_error(
                                    Some(remote),
                                    Some(format!("{hash}:refs/heads/{target_branch}")),
                                    false,
                                    false,
                                    &err,
                                    cx,
                                );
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

    pub fn push_tag_to_origin(&mut self, name: &str, cx: &mut Context<Self>) {
        let remote = self
            .active_tab()
            .and_then(|t| t.remotes.first().map(|r| r.name.clone()))
            .unwrap_or_else(|| "origin".to_string());
        let tag = name.to_string();
        let busy = self.tf("busy.pushing_tag", &[("name", &tag)]);
        let ok = self.tf("toast.pushed_tag", &[("name", &tag), ("remote", &remote)]);
        self.run_async_git_op(busy, ok, move |repo| repo.push_tag(&remote, &tag), cx);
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
        self.run_async_git_op(busy, ok, move |repo| repo.delete_remote_tag(&r, &tag), cx);
    }
}
