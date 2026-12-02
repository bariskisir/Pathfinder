use super::syntax::render_split_cell;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_styled_code_text;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{DiffLine, DiffLineKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_unified_line_row(
    h_idx: usize,
    l_idx: usize,
    line: &DiffLine,
    selectable: bool,
    is_selected: bool,
    row_h: f32,
    file_path: &str,
    live_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let add_bg = color_to_hsla(p.diff_inserted_line_bg);
    let add_word_bg = color_to_hsla(p.diff_inserted_word_bg);
    let del_bg = color_to_hsla(p.diff_removed_line_bg);
    let del_word_bg = color_to_hsla(p.diff_removed_word_bg);
    let add_gutter = color_to_hsla(p.gutter_added);
    let del_gutter = color_to_hsla(p.gutter_deleted);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);

    let (row_bg, gutter_col, prefix, word_bg) = match line.kind {
        DiffLineKind::Addition => (add_bg, add_gutter, "+", add_word_bg),
        DiffLineKind::Deletion => (del_bg, del_gutter, "-", del_word_bg),
        DiffLineKind::Context => (bg, gpui_kit::transparent_black(), " ", bg),
        DiffLineKind::NoNewline => (bg, gpui_kit::transparent_black(), "\\", bg),
    };
    let old_no = line.old_lineno.map(|n| n.to_string()).unwrap_or_default();
    let new_no = line.new_lineno.map(|n| n.to_string()).unwrap_or_default();

    let mut row_el = div()
        .id(SharedString::from(format!("dl-{h_idx}-{l_idx}")))
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .font_family("Consolas")
        .text_xs()
        .bg(if is_selected { sel_bg } else { row_bg });
    row_el = if live_wrap {
        row_el.items_stretch()
    } else {
        row_el.items_center()
    };

    row_el
        .when(selectable, |el| {
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_diff_line(h_idx, l_idx, cx);
                }))
        })
        .child(div().w(px(3.0)).h_full().flex_shrink_0().bg(gutter_col))
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(40.0))
                    .pr(px(4.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(muted)
                    .child(old_no),
            )
            .child(
                div()
                    .w(px(40.0))
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(muted)
                    .child(new_no),
            )
        })
        .child(
            div()
                .w(px(14.0))
                .flex_shrink_0()
                .line_height(px(18.0))
                .text_color(muted)
                .child(prefix),
        )
        .child(render_styled_code_text(
            file_path,
            &line.content,
            &line.inline_spans,
            fg,
            word_bg,
            live_wrap,
            p,
        ))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_split_line_row(
    idx: usize,
    file_path: &str,
    left: Option<&DiffLine>,
    right: Option<&DiffLine>,
    row_h: f32,
    live_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let empty_cell_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let left_cell = render_split_cell(
        file_path,
        left,
        true,
        bg,
        empty_cell_bg,
        color_to_hsla(p.diff_removed_line_bg),
        color_to_hsla(p.diff_removed_word_bg),
        color_to_hsla(p.gutter_deleted),
        fg,
        muted,
        live_wrap,
        show_line_numbers,
        p,
    );
    let right_cell = render_split_cell(
        file_path,
        right,
        false,
        bg,
        empty_cell_bg,
        color_to_hsla(p.diff_inserted_line_bg),
        color_to_hsla(p.diff_inserted_word_bg),
        color_to_hsla(p.gutter_added),
        fg,
        muted,
        live_wrap,
        show_line_numbers,
        p,
    );

    div()
        .id(SharedString::from(format!("ds-{idx}")))
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .border_b_1()
        .border_color(empty_cell_bg)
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
