use crate::review::{PullRequestDetail, PullRequestState, ReviewDecision};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render(
    app: &mut PathFinderApp,
    detail: &PullRequestDetail,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let scroll = app.review_ui.detail_scroll.clone();
    let mut timeline = div()
        .id("rb-conv-scroll")
        .debug_selector(|| "rb-conv-scroll".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(12.0))
        .pr(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child(format!("@{} · {}", detail.summary.author, detail.summary.created_at)),
                )
                .child(div().text_xs().text_color(if detail.body.trim().is_empty() { muted } else { fg }).child(
                    if detail.body.trim().is_empty() { t("review.no_description") } else { detail.body.clone() },
                )),
        );

    if let Some(merged_at) = &detail.merged_at {
        let by = detail.merged_by.as_deref().unwrap_or(&detail.summary.author);
        timeline = timeline.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(accent.opacity(0.14))
                .border_1()
                .border_color(accent.opacity(0.4))
                .text_xs()
                .text_color(fg)
                .child(cat.tf("review.merged_banner", &[("user", by), ("date", merged_at)])),
        );
    }

    for rev in &detail.reviews {
        let badge_col = match rev.state.as_str() {
            "APPROVED" => ok_fg,
            "CHANGES_REQUESTED" => err_fg,
            _ => accent,
        };
        let mut card = div()
            .p(px(10.0))
            .rounded(px(4.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(rev.author.clone()),
                            )
                            .child(
                                div()
                                    .px(px(6.0))
                                    .py(px(1.0))
                                    .rounded(px(3.0))
                                    .bg(badge_col.opacity(0.18))
                                    .text_color(badge_col)
                                    .child(rev.state.clone()),
                            ),
                    )
                    .child(div().text_color(muted).child(rev.submitted_at.clone())),
            );
        if !rev.body.trim().is_empty() {
            card = card.child(div().text_xs().text_color(fg).child(rev.body.clone()));
        }
        timeline = timeline.child(card);
    }

    for cmt in &detail.comments {
        timeline = timeline.child(comment_card(&cmt.author, &cmt.created_at, &cmt.body, None, &p));
    }

    for inline in &detail.review_comments {
        let loc = match (&inline.path, inline.line) {
            (Some(path), Some(line)) => Some(format!("{path}:{line}")),
            (Some(path), None) => Some(path.clone()),
            _ => None,
        };
        timeline =
            timeline.child(comment_card(&inline.author, &inline.created_at, &inline.body, loc.as_deref(), &p));
    }

    if detail.comments.is_empty() && detail.reviews.is_empty() && detail.review_comments.is_empty() {
        timeline = timeline.child(div().text_xs().text_color(muted).child(t("review.no_comments")));
    }

    let num = detail.summary.number;
    let is_open = detail.summary.state == PullRequestState::Open;
    let mut composer_btns = div().flex().items_center().flex_wrap().gap(px(6.0)).child(pill_btn(
        "rb-post-comment".into(),
        t("review.post_comment"),
        accent,
        accent_fg,
        cx.listener(move |this, _, w, cx| this.post_review_comment_async(num, w, cx)),
    ));
    if is_open {
        composer_btns = composer_btns
            .child(pill_btn(
                "rb-review-approve".into(),
                t("review.approve"),
                ok_fg.opacity(0.22),
                ok_fg,
                cx.listener(move |this, _, w, cx| {
                    this.submit_pull_request_review_async(num, ReviewDecision::Approve, w, cx);
                }),
            ))
            .child(pill_btn(
                "rb-review-changes".into(),
                t("review.request_changes"),
                widget_bg,
                err_fg,
                cx.listener(move |this, _, w, cx| {
                    this.submit_pull_request_review_async(num, ReviewDecision::RequestChanges, w, cx);
                }),
            ));
    }

    let composer = div()
        .flex_shrink_0()
        .p(px(10.0))
        .bg(card_bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(div().h(px(84.0)).child(Textarea::new(&app.review_ui.comment_input).small().h_full()))
        .child(composer_btns);

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .id("rb-conv-wrap")
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .child(timeline)
                .vertical_scrollbar(&scroll),
        )
        .child(composer)
}

fn comment_card(
    author: &str,
    created_at: &str,
    body: &str,
    location: Option<&str>,
    p: &crate::foundation::PathFinderPalette,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let accent = color_to_hsla(p.accent_blue);

    let mut card = div()
        .p(px(10.0))
        .rounded(px(4.0))
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(fg).child(author.to_string()))
                .child(div().text_color(muted).child(created_at.to_string())),
        );
    if let Some(loc) = location {
        card = card.child(div().text_xs().text_color(accent).child(loc.to_string()));
    }
    card.child(div().text_xs().text_color(fg).child(body.to_string()))
}
