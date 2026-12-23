use super::*;

pub(crate) fn render_clear_stashes_confirm(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("ctx.stash.clear_all"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().flex().items_start().gap(px(14.0)).child(warning_triangle_badge(p)).child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg)
                                .child(t("confirm.clear_stashes_heading")),
                        )
                        .child(div().text_xs().text_color(muted).child(t("confirm.clear_stashes_hint"))),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(danger_btn(
                        "clear-stashes-ok",
                        t("ctx.stash.clear_all"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.clear_all_stashes(cx);
                        }),
                    ))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(crate) fn render_undo_last_commit_confirm(
    app: &mut PathFinderApp,
    subject: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("menu.local.undo_last_commit"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().flex().items_start().gap(px(14.0)).child(question_circle_badge(p)).child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg)
                                .child(t("confirm.undo_commit_heading")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(cat.tf("confirm.undo_commit_hint", &[("subject", &subject)])),
                        ),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(primary_btn(
                        "undo-commit-ok",
                        t("menu.local.undo_last_commit"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.undo_last_commit(cx);
                        }),
                    ))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(crate) fn render_abort_operation_confirm(
    app: &mut PathFinderApp,
    kind: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("banner.abort"),
        450.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().flex().items_start().gap(px(14.0)).child(warning_triangle_badge(p)).child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg)
                                .child(cat.tf("confirm.abort_op_heading", &[("kind", &kind)])),
                        )
                        .child(div().text_xs().text_color(muted).child(t("confirm.abort_op_hint"))),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(danger_btn(
                        "abort-op-ok",
                        t("banner.abort"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.abort_in_progress_op(cx);
                        }),
                    ))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}
