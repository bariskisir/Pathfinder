use super::*;

impl PathFinderApp {
    pub fn post_review_comment_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.modal_input_1.read(cx).value().trim().to_string();
        if body.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard { target: Some(t), selected_number: Some(n), .. } =
                &tab.special_view
            {
                Some((t.clone(), *n))
            } else {
                None
            }
        }) else {
            return;
        };

        self.modal_input_1.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_comment_posted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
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
        })
        .detach();
    }

    pub fn submit_review_decision_async(&mut self, decision: ReviewDecision, cx: &mut Context<Self>) {
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard { target: Some(t), selected_number: Some(n), .. } =
                &tab.special_view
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
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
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
        })
        .detach();
    }

    pub fn merge_review_pr_async(&mut self, method: MergePullRequestMethod, cx: &mut Context<Self>) {
        let Some((target, number)) = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ReviewBoard { target: Some(t), selected_number: Some(n), .. } =
                &tab.special_view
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
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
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
        })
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
            if let ActiveSpecialView::ReviewBoard { target: Some(t), .. } = &tab.special_view {
                Some(t.clone())
            } else {
                None
            }
        }) else {
            return;
        };
        let req = CreatePullRequestRequest { title, body, source_branch, target_branch, draft: false };
        self.toggle_review_create_mode(false, window, cx);
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_created").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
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
        })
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
