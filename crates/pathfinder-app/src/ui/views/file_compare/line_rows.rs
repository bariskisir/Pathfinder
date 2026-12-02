use super::cells::{render_fc_plain_cell, render_fc_split_cell};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{DiffLine, DiffLineKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_split_row(
    idx: usize,
    file_path: &str,
    left: Option<&DiffLine>,
    right: Option<&DiffLine>,
    is_active_change: bool,
    row_h: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let focus_border = color_to_hsla(p.focus_border);
    let add_bg = color_to_hsla(p.diff_inserted_line_bg);
    let add_word_bg = color_to_hsla(p.diff_inserted_word_bg);
    let del_bg = color_to_hsla(p.diff_removed_line_bg);
    let del_word_bg = color_to_hsla(p.diff_removed_word_bg);
    let add_gutter = color_to_hsla(p.gutter_added);
    let del_gutter = color_to_hsla(p.gutter_deleted);

    let left_gutter = if is_active_change && left.is_some_and(|l| l.kind != DiffLineKind::Context) {
        focus_border
    } else {
        del_gutter
    };
    let right_gutter = if is_active_change && right.is_some_and(|r| r.kind != DiffLineKind::Context)
    {
        focus_border
    } else {
        add_gutter
    };

    let left_cell = render_fc_split_cell(
        file_path,
        left,
        true,
        bg,
        empty_bg,
        del_bg,
        del_word_bg,
        left_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let right_cell = render_fc_split_cell(
        file_path,
        right,
        false,
        bg,
        empty_bg,
        add_bg,
        add_word_bg,
        right_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );

    div()
        .id(SharedString::from(format!("fc-row-{idx}")))
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .border_b_1()
        .border_color(if is_active_change {
            color_to_hsla(p.diff_hunk_bg)
        } else {
            empty_bg
        })
        .child(
            div()
                .w_1_2()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .border_r_1()
                .border_color(border)
                .child(left_cell),
        )
        .child(
            div()
                .w_1_2()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(right_cell),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_plain_row(
    idx: usize,
    file_path: &str,
    line_no: u32,
    left_text: Option<&str>,
    right_text: Option<&str>,
    row_h: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let no_str = line_no.to_string();

    let left_pane = render_fc_plain_cell(
        file_path,
        left_text,
        &no_str,
        bg,
        empty_bg,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let right_pane = render_fc_plain_cell(
        file_path,
        right_text,
        &no_str,
        bg,
        empty_bg,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );

    div()
        .id(SharedString::from(format!("fc-plain-{idx}")))
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .border_b_1()
        .border_color(empty_bg)
        .child(
            div()
                .w_1_2()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .border_r_1()
                .border_color(border)
                .child(left_pane),
        )
        .child(
            div()
                .w_1_2()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(right_pane),
        )
        .into_any_element()
}
