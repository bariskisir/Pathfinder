use crate::review::{
    CreatePullRequestRequest, MergePullRequestMethod, MergePullRequestRequest, PullRequestState, ReviewClient,
    ReviewCredentialStore,
};
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewDetailTab, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn merge_pull_request_async(&mut self, number: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some((target, method, delete_remote_branch, head_sha, source_branch, is_fork)) =
            self.active_tab().and_then(|tab| {
                let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
                    return None;
                };
                let t = state.target.clone()?;
                let summary = state
                    .detail
                    .as_ref()
                    .map(|d| &d.summary)
                    .or_else(|| state.pull_requests.iter().find(|p| p.number == number));
                Some((
                    t,
                    state.merge_method,
                    state.delete_remote_branch,
                    summary.map(|s| s.head_sha.clone()).filter(|s| !s.is_empty()),
                    summary.map(|s| s.source_branch.clone()),
                    summary.is_some_and(|s| s.is_fork),
                ))
            })
        else {
            return;
        };

        let commit_title = self.review_ui.merge_title_input.read(cx).value().trim().to_string();
        self.review_ui.merge_title_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        let req = MergePullRequestRequest {
            method,
            commit_title: (!commit_title.is_empty()).then_some(commit_title),
            commit_message: None,
            head_sha,
            delete_remote_branch,
        };
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_merged").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.merge_pull_request(
                        number,
                        &req,
                        source_branch.as_deref(),
                        is_fork,
                    )
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(()) => {
                        if let Some(tab) = app.active_tab_mut()
                            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                        {
                            state.merge_panel_open = false;
                        }
                        app.notify_toast(ToastKind::Success, ok, cx);
                        app.sync_review_board(cx);
                        app.refresh_active_repo(cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn set_review_merge_method(&mut self, method: MergePullRequestMethod, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.merge_method = method;
        }
        cx.notify();
    }

    pub fn toggle_pull_request_state_async(&mut self, number: u64, close: bool, cx: &mut Context<Self>) {
        let Some((_root, target)) = self.active_review_context() else {
            return;
        };
        let busy = self.t("busy.review_action").to_string();
        let ok = if close {
            self.t("toast.review_pr_closed").to_string()
        } else {
            self.t("toast.review_pr_reopened").to_string()
        };
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.update_pull_request_state(number, close)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(_) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        app.sync_review_board(cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn create_pull_request_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.modal_input_1.read(cx).value().trim().to_string();
        let body = self.review_ui.pr_body_input.read(cx).value().trim().to_string();
        let Some((target, draft, source_owner, source_branch, target_branch)) =
            self.active_tab().and_then(|tab| {
                let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
                    return None;
                };
                let dst_target = state
                    .create_pr_repos
                    .iter()
                    .find(|r| r.project_path.eq_ignore_ascii_case(&state.create_pr_target_repo))
                    .or(state.target.as_ref())
                    .cloned()?;
                let src_owner = state
                    .create_pr_repos
                    .iter()
                    .find(|r| r.project_path.eq_ignore_ascii_case(&state.create_pr_source_repo))
                    .map(|r| r.owner.clone())
                    .unwrap_or_else(|| dst_target.owner.clone());
                Some((
                    dst_target,
                    state.create_pr_draft,
                    src_owner,
                    state.create_pr_source.trim().to_string(),
                    state.create_pr_target.trim().to_string(),
                ))
            })
        else {
            return;
        };
        if title.is_empty() || source_branch.is_empty() || target_branch.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        if source_owner.eq_ignore_ascii_case(&target.owner) && source_branch == target_branch {
            let msg = self.t("review.create_same_branch_error").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }

        let req = CreatePullRequestRequest {
            title,
            body,
            source_owner: Some(source_owner),
            source_branch,
            target_branch,
            draft,
        };
        self.modal_input_1.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.review_ui.pr_body_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));

        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_pr_created").to_string();
        let target_clone = target.clone();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.create_pull_request(&req)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(created) => {
                        if let Some(tab) = app.active_tab_mut()
                            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                        {
                            state.target = Some(target_clone);
                            state.creating_pr = false;
                            state.state_filter = PullRequestState::Open;
                            state.selected_number = Some(created.number);
                            state.detail_tab = ReviewDetailTab::Conversation;
                        }
                        app.notify_toast(ToastKind::Success, ok, cx);
                        app.sync_review_board(cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }
}
