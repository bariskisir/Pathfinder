use crate::state::{ActiveSpecialView, PathFinderApp, SplitFocusArea, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};
use pathfinder_git::parse_remote_url;
use pathfinder_review::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestState, ReviewClient,
    ReviewCredentialStore, ReviewDecision, ReviewProviderKind, ReviewTarget, detect_review_target,
};

impl PathFinderApp {
    pub(crate) fn resolve_active_review_target(&self) -> Result<ReviewTarget, String> {
        let Some(tab) = self.active_tab() else {
            return Err(self.t("review.no_repo").to_string());
        };
        let remote_url = tab
            .remotes
            .iter()
            .find(|r| r.name == "origin")
            .or_else(|| tab.remotes.first())
            .map(|r| r.fetch_url.clone())
            .ok_or_else(|| self.t("review.no_remote").to_string())?;

        let host = parse_remote_url(&remote_url).map(|p| p.host);
        let cfg = host.as_deref().and_then(|h| {
            self.settings
                .review_configs
                .iter()
                .find(|c| c.host.eq_ignore_ascii_case(h))
        });
        let custom_provider = cfg.and_then(|c| ReviewProviderKind::from_slug(&c.provider));
        let custom_api = cfg.and_then(|c| c.api_base_url.as_deref());

        detect_review_target(&remote_url, custom_provider, custom_api).map_err(|e| e.to_string())
    }

    /// Opens the integrated Pull Request / Merge Request Review Board.
    pub fn open_review_board(
        &mut self,
        creating_pr: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;
        self.special_view_focus = SplitFocusArea::List;

        let target_res = self.resolve_active_review_target();
        let (target, error) = match target_res {
            Ok(t) => (Some(t), None),
            Err(e) => (None, Some(e)),
        };

        if creating_pr {
            let src_branch = self
                .active_tab()
                .and_then(|t| t.status.branch.head_name.clone())
                .unwrap_or_default();
            self.modal_input_1
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
            self.modal_input_2
                .update(cx, |s, cx| s.set_value(src_branch, window, cx));
            self.modal_input_3
                .update(cx, |s, cx| s.set_value("main".to_string(), window, cx));
            self.code_editor_input.update(cx, |s, cx| {
                s.set_highlighter("", cx);
                s.set_value(String::new(), window, cx);
            });
        } else {
            self.modal_input_1
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }

        let should_sync = target.is_some() && !creating_pr;
        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::ReviewBoard {
                target,
                state_filter: PullRequestState::Open,
                pull_requests: Vec::new(),
                selected_number: None,
                detail: None,
                loading: should_sync,
                error,
                creating_pr,
            };
        }
        cx.notify();

        if should_sync {
            self.sync_review_board(cx);
        }
    }

    /// Synchronizes pull/merge requests for the active Review Board off the UI thread.
    pub fn sync_review_board(&mut self, cx: &mut Context<Self>) {
        let Some((root, target, state_filter)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard {
                target,
                state_filter,
                loading,
                error,
                ..
            } = &mut tab.special_view
            else {
                return None;
            };
            let t = target.clone()?;
            *loading = true;
            *error = None;
            Some((tab.repo.root().to_path_buf(), t, *state_filter))
        }) else {
            return;
        };

        let busy = self.t("busy.review_sync").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        let list = client.list_pull_requests(state_filter)?;
                        let first_detail = list
                            .first()
                            .and_then(|pr| client.get_pull_request_detail(pr.number).ok());
                        Ok::<_, pathfinder_review::ReviewError>((list, first_detail))
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::ReviewBoard {
                            pull_requests,
                            selected_number,
                            detail,
                            loading,
                            error,
                            ..
                        } = &mut tab.special_view
                    {
                        *loading = false;
                        match res {
                            Ok((list, first_detail)) => {
                                *selected_number = list.first().map(|p| p.number);
                                *pull_requests = list;
                                *detail = first_detail.map(Box::new);
                                *error = None;
                            }
                            Err(err) => {
                                *error = Some(err.to_string());
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub fn set_review_state_filter(&mut self, next: PullRequestState, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard {
                state_filter,
                creating_pr,
                ..
            } = &mut tab.special_view
        {
            *state_filter = next;
            *creating_pr = false;
        }
        self.sync_review_board(cx);
    }

    pub fn toggle_review_create_mode(
        &mut self,
        create: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let src_branch = self
            .active_tab()
            .and_then(|t| t.status.branch.head_name.clone())
            .unwrap_or_default();
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard { creating_pr, .. } = &mut tab.special_view
        {
            *creating_pr = create;
        }
        if create {
            self.modal_input_1
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
            self.modal_input_2
                .update(cx, |s, cx| s.set_value(src_branch, window, cx));
            self.modal_input_3
                .update(cx, |s, cx| s.set_value("main".to_string(), window, cx));
            self.code_editor_input.update(cx, |s, cx| {
                s.set_highlighter("", cx);
                s.set_value(String::new(), window, cx);
            });
        } else {
            self.modal_input_1
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }
        cx.notify();
    }

    pub fn select_review_pr(&mut self, number: u64, cx: &mut Context<Self>) {
        let Some((root, target)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard {
                target,
                selected_number,
                creating_pr,
                loading,
                ..
            } = &mut tab.special_view
            else {
                return None;
            };
            *creating_pr = false;
            *selected_number = Some(number);
            *loading = true;
            Some((tab.repo.root().to_path_buf(), target.clone()?))
        }) else {
            return;
        };
        cx.notify();

        let busy = self.t("busy.review_detail").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        client.get_pull_request_detail(number)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::ReviewBoard {
                            selected_number,
                            detail,
                            loading,
                            error,
                            ..
                        } = &mut tab.special_view
                        && *selected_number == Some(number)
                    {
                        *loading = false;
                        match res {
                            Ok(d) => {
                                *detail = Some(Box::new(d));
                                *error = None;
                            }
                            Err(e) => *error = Some(e.to_string()),
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub fn post_review_comment_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.modal_input_1.read(cx).value().trim().to_string();
        if body.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard {
                target: Some(t),
                selected_number: Some(n),
                ..
            } = &tab.special_view
            {
                Some((t.clone(), *n))
            } else {
                None
            }
        }) else {
            return;
        };

        self.modal_input_1
            .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_comment_posted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        client.post_comment(number, &body)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.notify_toast(ToastKind::Success, ok, cx);
                            app.select_review_pr(number, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn submit_review_decision_async(
        &mut self,
        decision: ReviewDecision,
        cx: &mut Context<Self>,
    ) {
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard {
                target: Some(t),
                selected_number: Some(n),
                ..
            } = &tab.special_view
            {
                Some((t.clone(), *n))
            } else {
                None
            }
        }) else {
            return;
        };
        let comment = self.modal_input_1.read(cx).value().trim().to_string();
        let body = (!comment.is_empty()).then_some(comment);
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_submitted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        client.submit_review(number, decision, body.as_deref())
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.notify_toast(ToastKind::Success, ok, cx);
                            app.select_review_pr(number, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn merge_review_pr_async(
        &mut self,
        method: MergePullRequestMethod,
        cx: &mut Context<Self>,
    ) {
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard {
                target: Some(t),
                selected_number: Some(n),
                ..
            } = &tab.special_view
            {
                Some((t.clone(), *n))
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_merged").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        client.merge_pull_request(number, method)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.notify_toast(ToastKind::Success, ok, cx);
                            app.sync_review_board(cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn create_review_pr_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.modal_input_1.read(cx).value().trim().to_string();
        let source_branch = self.modal_input_2.read(cx).value().trim().to_string();
        let target_branch = self.modal_input_3.read(cx).value().trim().to_string();
        let body = self.code_editor_input.read(cx).value().to_string();
        if title.is_empty() || source_branch.is_empty() || target_branch.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some(target) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard {
                target: Some(t), ..
            } = &tab.special_view
            {
                Some(t.clone())
            } else {
                None
            }
        }) else {
            return;
        };
        let req = CreatePullRequestRequest {
            title,
            body,
            source_branch,
            target_branch,
            draft: false,
        };
        self.toggle_review_create_mode(false, window, cx);
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_created").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let token =
                            ReviewCredentialStore::load_token(target.provider, &target.host)?;
                        let client = ReviewClient::new(target, token)?;
                        client.create_pull_request(&req)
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
            },
        )
        .detach();
    }

    pub fn checkout_review_pr_branch_async(&mut self, branch: String, cx: &mut Context<Self>) {
        if branch.trim().is_empty() {
            return;
        }
        let busy = self.tf("busy.checking_out", &[("target", &branch)]);
        let ok = self.tf("toast.checked_out", &[("target", &branch)]);
        self.run_async_git_op(busy, ok, move |repo| repo.checkout(&branch), cx);
    }
}
