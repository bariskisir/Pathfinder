use crate::ui::views::render_styled_code_text;
use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_plain_cell(
    file_path: &str,
    content: Option<&str>,
    line_no: &str,
    base_bg: Hsla,
    empty_bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let Some(text) = content else {
        return div().size_full().bg(empty_bg);
    };
    let mut cell = div()
        .size_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .bg(base_bg);
    cell = if word_wrap {
        cell.items_stretch()
    } else {
        cell.items_center()
    };

    cell.child(
        div()
            .w(px(4.0))
            .h_full()
            .flex_shrink_0()
            .bg(gpui_kit::transparent_black()),
    )
    .when(show_line_numbers, |el| {
        el.child(
            div()
                .w(px(44.0))
                .pr(px(8.0))
                .flex_shrink_0()
                .line_height(px(18.0))
                .text_right()
                .text_color(muted)
                .child(line_no.to_string()),
        )
    })
    .when(!show_line_numbers, |el| {
        el.child(div().w(px(6.0)).flex_shrink_0())
    })
    .child(
        div()
            .flex_1()
            .min_w(px(0.0))
            .pr(px(6.0))
            .overflow_hidden()
            .child(render_styled_code_text(
                file_path,
                text,
                &[],
                fg,
                base_bg,
                word_wrap,
                p,
            )),
    )
}
