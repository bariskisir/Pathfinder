use crate::review::{PullRequestSummary, pr_local_branch_name};
use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub fn checkout_pr_for_testing_async(&mut self, pr: PullRequestSummary, cx: &mut Context<Self>) {
        let Some((repo, target, prev_branch)) = self.active_tab().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
                return None;
            };
            let t = state.target.clone()?;
            let cur = tab.status.branch.head_name.clone();
            Some((tab.repo.clone(), t, cur))
        }) else {
            return;
        };
        let local_branch = pr_local_branch_name(&pr.author, &pr.source_branch);
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
            && state.return_branch.is_none()
            && let Some(prev) = prev_branch.filter(|b| !b.starts_with("pr/"))
        {
            state.return_branch = Some(prev);
        }
        let remote_name = target.remote_name;
        let pr_number = pr.number;
        let busy = self.tf("busy.review_checkout", &[("branch", &local_branch)]);
        let ok = self.tf("toast.review_checked_out", &[("branch", &local_branch)]);
        let root = repo.root().to_path_buf();
        let b_clone = local_branch;
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move { repo.fetch_and_checkout_pull_request(&remote_name, pr_number, &b_clone) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(()) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        if app.active_tab().is_some_and(|t| t.repo.root() == root) {
                            app.refresh_active_repo(cx);
                        }
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn checkout_pr_in_worktree_async(&mut self, pr: PullRequestSummary, cx: &mut Context<Self>) {
        let Some((repo, target)) = self.active_tab().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
                return None;
            };
            Some((tab.repo.clone(), state.target.clone()?))
        }) else {
            return;
        };
        let local_branch = pr_local_branch_name(&pr.author, &pr.source_branch);
        let root = repo.root().to_path_buf();
        let parent = root.parent().unwrap_or(&root);
        let dir_name = root.file_name().and_then(|n| n.to_str()).unwrap_or("repo");
        let wt_path = parent.join(format!("{dir_name}-pr-{}", pr.number));
        let remote_name = target.remote_name;
        let pr_number = pr.number;
        let wt_display = wt_path.display().to_string();
        let busy = self.tf("busy.review_checkout", &[("branch", &local_branch)]);
        let ok = self.tf("toast.review_worktree_created", &[("branch", &local_branch), ("path", &wt_display)]);
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    repo.add_pull_request_worktree(&remote_name, pr_number, &local_branch, &wt_path)?;
                    Ok::<_, crate::git::GitError>(wt_path)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(wt_path) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        let _ = app.open_repository_path(wt_path, cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn cleanup_pr_test_branch_async(
        &mut self,
        pr_branch: String,
        return_branch: String,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let busy = self.tf("busy.review_cleanup", &[("branch", &pr_branch)]);
        let ok = self.tf("toast.review_branch_cleaned", &[("branch", &pr_branch), ("back", &return_branch)]);
        let pr_b = pr_branch;
        let ret_b = return_branch;
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move { repo.cleanup_pull_request_branch(&pr_b, &ret_b) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(()) => {
                        if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                        {
                            state.return_branch = None;
                        }
                        app.notify_toast(ToastKind::Success, ok, cx);
                        if app.active_tab().is_some_and(|t| t.repo.root() == root) {
                            app.refresh_active_repo(cx);
                        }
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }
}
