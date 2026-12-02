use crate::ui::views::render_styled_code_text;
use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{DiffLine, DiffLineKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_split_cell(
    file_path: &str,
    line: Option<&DiffLine>,
    is_left: bool,
    base_bg: Hsla,
    empty_bg: Hsla,
    tint_bg: Hsla,
    word_bg: Hsla,
    gutter_accent: Hsla,
    fg: Hsla,
    muted: Hsla,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let Some(l) = line else {
        return div().size_full().bg(empty_bg);
    };
    let is_changed = matches!(l.kind, DiffLineKind::Addition | DiffLineKind::Deletion);
    let bg = if is_changed { tint_bg } else { base_bg };
    let gutter = if is_changed {
        gutter_accent
    } else {
        gpui_kit::transparent_black()
    };
    let no = if is_left {
        l.old_lineno.or(l.new_lineno)
    } else {
        l.new_lineno.or(l.old_lineno)
    }
    .map(|n| n.to_string())
    .unwrap_or_default();

    let mut cell = div()
        .size_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .bg(bg);
    cell = if word_wrap {
        cell.items_stretch()
    } else {
        cell.items_center()
    };

    cell.child(div().w(px(4.0)).h_full().flex_shrink_0().bg(gutter))
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(44.0))
                    .pr(px(8.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(muted)
                    .child(no),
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
                    &l.content,
                    &l.inline_spans,
                    fg,
                    word_bg,
                    word_wrap,
                    p,
                )),
        )
}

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
