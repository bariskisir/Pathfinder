use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_review::{
    MergePullRequestMethod, PullRequestDetail, PullRequestState, ReviewDecision,
};

pub(super) fn render_pr_detail_pane(
    app: &PathFinderApp,
    detail: Option<PullRequestDetail>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let warn_fg = color_to_hsla(p.warning_fg);
    let err_fg = color_to_hsla(p.error_fg);
    let scroll = app.error_dialog_scroll_handle.clone();

    let Some(detail) = detail else {
        return div()
            .size_full()
            .p(px(16.0))
            .text_xs()
            .text_color(muted)
            .child(t("review.select_pr_hint"))
            .into_any_element();
    };

    let pr = &detail.summary;
    let is_open = pr.state == PullRequestState::Open;
    let src_branch = pr.source_branch.clone();
    let web_url = pr.web_url.clone();

    let mut checks_strip = div().flex().flex_wrap().gap(px(4.0));
    for chk in &detail.checks {
        let color = match chk.conclusion.as_deref() {
            Some("success" | "passed") => ok_fg,
            Some("failure" | "failed" | "timed_out") => err_fg,
            _ => warn_fg,
        };
        let label = match chk.conclusion.as_deref() {
            Some(c) => format!("{}: {c}", chk.name),
            None => format!("{}: {}", chk.name, chk.status),
        };
        checks_strip = checks_strip.child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .bg(side_bg)
                .border_1()
                .border_color(border)
                .text_xs()
                .text_color(color)
                .child(label),
        );
    }

    let mut body_col = div()
        .id("rb-detail-scroll")
        .flex_1()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(12.0))
        .pr(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(format!("#{} — {}", pr.number, pr.title)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(pill_btn(
                            "rb-checkout".into(),
                            t("review.checkout_branch"),
                            color_to_hsla(p.widget_bg),
                            fg,
                            cx.listener(move |this, _, _, cx| {
                                this.checkout_review_pr_branch_async(src_branch.clone(), cx);
                            }),
                        ))
                        .when(!web_url.is_empty(), |el| {
                            el.child(pill_btn(
                                "rb-open-web".into(),
                                t("review.open_in_browser"),
                                color_to_hsla(p.widget_bg),
                                fg,
                                cx.listener(move |this, _, _, cx| {
                                    this.open_external_url(&web_url, cx);
                                }),
                            ))
                        }),
                ),
        )
        .child(div().text_xs().text_color(muted).child(format!(
            "@{} · {} -> {}",
            pr.author, pr.source_branch, pr.target_branch
        )))
        .when(!detail.checks.is_empty(), |el| el.child(checks_strip))
        .when(!detail.body.trim().is_empty(), |el| {
            el.child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(side_bg)
                    .border_1()
                    .border_color(border)
                    .text_xs()
                    .text_color(fg)
                    .child(detail.body.clone()),
            )
        });

    if !detail.comments.is_empty() {
        body_col = body_col.child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(muted)
                .child(t("review.comments_header")),
        );
        for c in &detail.comments {
            body_col = body_col.child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(side_bg)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(format!("@{} · {}", c.author, c.created_at)),
                    )
                    .child(div().text_xs().text_color(fg).child(c.body.clone())),
            );
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(body_col)
        .when(is_open, |el| {
            el.child(
                div()
                    .p(px(10.0))
                    .border_t_1()
                    .border_color(border)
                    .bg(side_bg)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(Input::new(&app.modal_input_1).small()))
                            .child(secondary_btn(
                                "rb-comment",
                                t("review.post_comment"),
                                p,
                                cx,
                                Box::new(PathFinderApp::post_review_comment_async),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(6.0))
                            .child(secondary_btn(
                                "rb-req-changes",
                                t("review.request_changes"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.submit_review_decision_async(
                                        ReviewDecision::RequestChanges,
                                        cx,
                                    );
                                }),
                            ))
                            .child(secondary_btn(
                                "rb-approve",
                                t("review.approve"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.submit_review_decision_async(ReviewDecision::Approve, cx);
                                }),
                            ))
                            .child(primary_btn(
                                "rb-merge",
                                t("review.merge_pr"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.merge_review_pr_async(MergePullRequestMethod::Merge, cx);
                                }),
                            )),
                    ),
            )
        })
        .into_any_element()
}
