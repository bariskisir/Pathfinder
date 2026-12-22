use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::input::Editor;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_create_pr_form(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .size_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("menu.review.create_pr")),
        )
        .child(modal_field(t("review.pr_title"), &app.modal_input_1, muted))
        .child(
            div()
                .flex()
                .gap(px(10.0))
                .child(div().flex_1().child(modal_field(
                    t("review.source_branch"),
                    &app.modal_input_2,
                    muted,
                )))
                .child(div().flex_1().child(modal_field(
                    t("review.target_branch"),
                    &app.modal_input_3,
                    muted,
                ))),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(140.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("review.description")),
                )
                .child(
                    div()
                        .flex_1()
                        .child(Editor::new(&app.code_editor_input).h_full()),
                ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(secondary_btn(
                    "rb-create-cancel",
                    t("common.cancel"),
                    p,
                    cx,
                    Box::new(|a, w, cx| a.toggle_review_create_mode(false, w, cx)),
                ))
                .child(primary_btn(
                    "rb-create-submit",
                    t("menu.review.create_pr"),
                    p,
                    cx,
                    Box::new(PathFinderApp::create_review_pr_async),
                )),
        )
}
