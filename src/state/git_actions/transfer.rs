use crate::state::types::TransferPlan;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub(in crate::state) fn prepare_transfer(
        &mut self,
        hashes: Vec<String>,
        revert: bool,
        no_commit: bool,
        append_sha: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let repo = tab.repo.clone();
        let origin = tab.session_id;
        let busy = self.tf(
            if revert { "busy.reverting" } else { "busy.cherry_picking" },
            &[("hash", &hashes.len().to_string())],
        );
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    hashes
                        .into_iter()
                        .map(|hash| {
                            let parents = repo.commit_parent_hashes(&hash)?;
                            Ok((hash, parents, None))
                        })
                        .collect::<crate::git::GitResult<Vec<_>>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if !app.finish_repo_job(Some(origin), cx) {
                    return;
                }
                match result {
                    Ok(commits) => {
                        app.continue_transfer(TransferPlan { origin, commits, revert, no_commit, append_sha }, cx)
                    }
                    Err(err) => app.notify_toast(ToastKind::Error, err.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub(crate) fn continue_transfer(&mut self, plan: TransferPlan, cx: &mut Context<Self>) {
        if self.active_session() != Some(plan.origin) {
            return;
        }
        if plan.commits.iter().any(|(_, parents, choice)| parents.len() > 1 && choice.is_none()) {
            self.modal = ActiveModal::SelectMainline(Box::new(plan));
            cx.notify();
            return;
        }
        self.modal = ActiveModal::None;
        let count = plan.commits.len().to_string();
        let busy =
            self.tf(if plan.revert { "busy.reverting" } else { "busy.cherry_picking" }, &[("hash", &count)]);
        let ok = self.tf(if plan.revert { "toast.reverted" } else { "toast.cherry_picked" }, &[("hash", &count)]);
        let mainline = plan.commits.iter().find_map(|(_, _, choice)| *choice);
        let compatible = plan.commits.iter().all(|(_, _, choice)| choice.unwrap_or(1) == mainline.unwrap_or(1));
        if plan.revert && !compatible {
            self.notify_toast(ToastKind::Warning, self.t("revert.mixed_parents").to_string(), cx);
            return;
        }
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                if !compatible {
                    for (hash, _, choice) in plan.commits {
                        repo.cherry_pick_mainline(&[hash], plan.no_commit, plan.append_sha, choice)?;
                    }
                    return Ok(());
                }
                let hashes = plan.commits.into_iter().map(|(hash, _, _)| hash).collect::<Vec<_>>();
                if plan.revert {
                    repo.revert_commits(&hashes, plan.no_commit, mainline)
                } else {
                    repo.cherry_pick_mainline(&hashes, plan.no_commit, plan.append_sha, mainline)
                }
            },
            cx,
        );
    }
}
