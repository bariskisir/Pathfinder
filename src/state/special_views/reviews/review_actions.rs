use crate::review::{InlineCommentRequest, ReviewClient, ReviewCredentialStore, ReviewDecision, ReviewTarget};
use crate::state::{ActiveSpecialView, InlineCommentDraft, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub(super) fn active_review_context(&self) -> Option<(std::path::PathBuf, ReviewTarget)> {
        let tab = self.active_tab()?;
        let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
            return None;
        };
        Some((tab.repo.root().to_path_buf(), state.target.clone()?))
    }

    pub fn open_inline_comment_draft(
        &mut self,
        path: String,
        line: u32,
        side: String,
        in_reply_to: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.review_ui.inline_comment_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.review_ui.inline_line_input.update(cx, |s, cx| s.set_value(line.max(1).to_string(), window, cx));
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.inline_draft = Some(InlineCommentDraft { path, line: line.max(1), side, in_reply_to });
        }
        cx.notify();
    }

    pub fn cancel_inline_comment_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.review_ui.inline_comment_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.inline_draft = None;
        }
        cx.notify();
    }

    pub fn post_review_comment_async(&mut self, number: u64, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.review_ui.comment_input.read(cx).value().trim().to_string();
        if body.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some((_root, target)) = self.active_review_context() else {
            return;
        };
        self.review_ui.comment_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_comment_posted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.post_comment(number, &body)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(()) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        app.select_review_pull_request(number, cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn post_review_inline_comment_async(&mut self, number: u64, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.review_ui.inline_comment_input.read(cx).value().trim().to_string();
        if body.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some((target, commit_id, draft)) = self.active_tab().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &tab.special_view else {
                return None;
            };
            let t = state.target.clone()?;
            let head_sha = state.detail.as_ref().map(|d| d.summary.head_sha.clone()).unwrap_or_default();
            let draft = state.inline_draft.clone()?;
            Some((t, head_sha, draft))
        }) else {
            return;
        };

        let line_override =
            self.review_ui.inline_line_input.read(cx).value().trim().parse::<u32>().ok().filter(|n| *n > 0);
        self.review_ui.inline_comment_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        let req = InlineCommentRequest {
            commit_id,
            path: draft.path,
            line: line_override.unwrap_or(draft.line),
            side: draft.side,
            body,
            in_reply_to: draft.in_reply_to,
        };
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_comment_posted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.post_inline_comment(number, &req)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(()) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        app.select_review_pull_request(number, cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn submit_pull_request_review_async(
        &mut self,
        number: u64,
        decision: ReviewDecision,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let body = self.review_ui.comment_input.read(cx).value().trim().to_string();
        if decision == ReviewDecision::RequestChanges && body.is_empty() {
            let msg = self.t("review.request_changes_requires_body").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some((_root, target)) = self.active_review_context() else {
            return;
        };
        let wh = window.window_handle();
        let busy = self.t("busy.review_action").to_string();
        let ok = self.t("toast.review_submitted").to_string();
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    ReviewClient::new(target, token)?.submit_review(
                        number,
                        decision,
                        (!body.is_empty()).then_some(body.as_str()),
                    )
                })
                .await;
            let ok_submit = this
                .update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.notify_toast(ToastKind::Success, ok, cx);
                            app.select_review_pull_request(number, cx);
                            true
                        }
                        Err(e) => {
                            app.notify_toast(ToastKind::Error, e.to_string(), cx);
                            false
                        }
                    }
                })
                .unwrap_or(false);
            if ok_submit {
                let _ = cx.update_window(wh, |_, w, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.review_ui.comment_input.update(cx, |s, cx| s.set_value(String::new(), w, cx));
                    });
                });
            }
        })
        .detach();
    }
}
