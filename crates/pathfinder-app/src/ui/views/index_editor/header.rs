use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};

fn pane_header(
    title: String,
    dot: Hsla,
    badge: Option<(String, Hsla, Hsla)>,
    fg: Hsla,
) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .bg(dot),
        )
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(title),
        )
        .when_some(badge, |el, (lbl, bg, fg_b)| {
            el.child(
                div()
                    .px(px(6.0))
                    .py(px(1.5))
                    .rounded(px(3.0))
                    .bg(bg)
                    .text_color(fg_b)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .child(lbl),
            )
        })
}

fn gutter_spacer(p: &PathFinderPalette) -> impl IntoElement {
    div()
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .border_x_1()
        .border_color(color_to_hsla(p.border))
        .bg(color_to_hsla(p.panel_bg))
}

pub(super) fn render_index_col_headers(
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    div()
        .h(px(26.0))
        .w_full()
        .flex()
        .items_center()
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .child(pane_header(
            cat.t("index_editor.head_readonly").to_string(),
            color_to_hsla(p.gutter_deleted),
            None,
            fg,
        ))
        .child(gutter_spacer(p))
        .child(pane_header(
            cat.t("index_editor.staged_editable").to_string(),
            accent,
            Some((
                cat.t("compare.editable_badge").to_string(),
                accent,
                accent_fg,
            )),
            fg,
        ))
        .child(gutter_spacer(p))
        .child(pane_header(
            cat.t("index_editor.local_readonly").to_string(),
            color_to_hsla(p.gutter_added),
            None,
            fg,
        ))
}
