use crate::foundation::PathFinderPalette;
use crate::review::ReviewComment;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px,
};

pub(super) fn render_inline_comments_strip(
    app: &PathFinderApp,
    pr_number: u64,
    file_path: &str,
    comments: &[&ReviewComment],
    draft: Option<&crate::state::InlineCommentDraft>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let scroll = app.review_ui.inline_comments_scroll.clone();
    let mut inner = div()
        .id("rb-inline-comments-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(8.0))
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

    for cmt in comments {
        let cmt_id = cmt.id;
        let ln = cmt.line.unwrap_or(1);
        let side = cmt.side.clone().unwrap_or_else(|| "RIGHT".to_string());
        let path_owned = file_path.to_string();
        inner = inner.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(3.0))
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
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child(cmt.author.clone()),
                                )
                                .child(div().text_color(accent).child(format!("L{ln}"))),
                        )
                        .child(pill_btn(
                            SharedString::from(format!("rb-reply-{cmt_id}")),
                            t("review.reply"),
                            widget_bg,
                            fg,
                            cx.listener(move |this, _, w, cx| {
                                this.open_inline_comment_draft(
                                    path_owned.clone(),
                                    ln,
                                    side.clone(),
                                    Some(cmt_id),
                                    w,
                                    cx,
                                );
                            }),
                        )),
                )
                .child(div().text_xs().text_color(fg).child(cmt.body.clone())),
        );
    }

    if let Some(dr) = draft {
        let composer = div()
            .id("rb-inline-composer")
            .debug_selector(|| "rb-inline-composer".to_string())
            .p(px(8.0))
            .rounded(px(4.0))
            .bg(color_to_hsla(p.editor_bg))
            .border_1()
            .border_color(accent)
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_xs()
                    .child(div().text_color(muted).child(t("review.line_number_label")))
                    .child(div().w(px(72.0)).child(Input::new(&app.review_ui.inline_line_input).small()))
                    .when_some(dr.in_reply_to, |el, rid| {
                        el.child(div().text_color(accent).child(format!("#{rid}")))
                    }),
            )
            .child(div().h(px(58.0)).child(Textarea::new(&app.review_ui.inline_comment_input).small().h_full()))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(6.0))
                    .child(pill_btn(
                        "rb-inline-cancel".into(),
                        t("common.cancel"),
                        widget_bg,
                        muted,
                        cx.listener(|this, _, w, cx| this.cancel_inline_comment_draft(w, cx)),
                    ))
                    .child(pill_btn(
                        "rb-inline-post".into(),
                        t("review.post_comment"),
                        accent,
                        accent_fg,
                        cx.listener(move |this, _, w, cx| this.post_review_inline_comment_async(pr_number, w, cx)),
                    )),
            );
        inner = inner.child(composer);
    }

    div()
        .h(px(if draft.is_some() { 185.0 } else { 115.0 }))
        .flex_shrink_0()
        .w_full()
        .bg(side_bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(8.0))
                .py(px(3.0))
                .border_b_1()
                .border_color(border)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(muted)
                .child(t("review.inline_comments_heading")),
        )
        .child(div().relative().flex_1().min_h(px(0.0)).overflow_hidden().child(inner).vertical_scrollbar(&scroll))
}
