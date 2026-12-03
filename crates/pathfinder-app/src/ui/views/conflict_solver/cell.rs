use crate::ui::views::render_styled_code_text;
use gpui_kit::{
    Hsla, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_cs_pane_cell(
    file_path: &str,
    line: Option<(u32, &str)>,
    cell_bg: Hsla,
    empty_bg: Hsla,
    gutter_col: Hsla,
    fg: Hsla,
    muted: Hsla,
    word_wrap: bool,
    show_line_numbers: bool,
    top_border: Option<Hsla>,
    bottom_border: Option<Hsla>,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let Some((lineno, content)) = line else {
        return div()
            .size_full()
            .bg(empty_bg)
            .when_some(top_border, |el, c| el.border_t_2().border_color(c))
            .when_some(bottom_border, |el, c| el.border_b_2().border_color(c));
    };

    let mut cell = div()
        .size_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .bg(cell_bg)
        .when_some(top_border, |el, c| el.border_t_2().border_color(c))
        .when_some(bottom_border, |el, c| el.border_b_2().border_color(c));
    cell = if word_wrap {
        cell.items_stretch()
    } else {
        cell.items_center()
    };

    cell.child(div().w(px(4.0)).h_full().flex_shrink_0().bg(gutter_col))
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(36.0))
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(muted)
                    .child(lineno.to_string()),
            )
        })
        .when(!show_line_numbers, |el| {
            el.child(div().w(px(6.0)).flex_shrink_0())
        })
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .pr(px(4.0))
                .overflow_hidden()
                .when(!content.is_empty(), |el| {
                    el.child(render_styled_code_text(
                        file_path,
                        content,
                        &[],
                        fg,
                        cell_bg,
                        word_wrap,
                        p,
                    ))
                })
                .when(content.is_empty(), |el| {
                    el.child(div().line_height(px(18.0)).child(" "))
                }),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn three_pane_row(
    id: SharedString,
    row_h: f32,
    bottom_border: Hsla,
    left: impl IntoElement,
    left_gutter: impl IntoElement,
    mid: impl IntoElement,
    right_gutter: impl IntoElement,
    right: impl IntoElement,
) -> gpui_kit::AnyElement {
    div()
        .id(id)
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .border_b_1()
        .border_color(bottom_border)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(left),
        )
        .child(left_gutter)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(mid),
        )
        .child(right_gutter)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(right),
        )
        .into_any_element()
}
