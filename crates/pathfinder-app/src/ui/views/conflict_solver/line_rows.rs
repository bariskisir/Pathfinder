use super::cell::{render_cs_pane_cell, three_pane_row};
use super::gutters::{conflict_side_gutter, empty_gutter};
use super::styles::compute_conflict_row_visual;
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, Hsla, SharedString};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_context_line_row(
    idx: usize,
    file_path: &str,
    ours_no: u32,
    merged_no: u32,
    theirs_no: u32,
    text: &str,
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
    let clear = gpui_kit::transparent_black();

    let mk = |no: u32| {
        render_cs_pane_cell(
            file_path,
            Some((no, text)),
            bg,
            empty_bg,
            clear,
            fg,
            muted,
            word_wrap,
            show_line_numbers,
            None,
            None,
            p,
        )
    };

    three_pane_row(
        SharedString::from(format!("cs-ctx-{idx}")),
        row_h,
        empty_bg,
        mk(ours_no),
        empty_gutter(empty_bg, border),
        mk(merged_no),
        empty_gutter(empty_bg, border),
        mk(theirs_no),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_conflict_line_row(
    idx: usize,
    block_id: usize,
    is_block_start: bool,
    is_block_end: bool,
    file_path: &str,
    ours: Option<(u32, &str)>,
    merged: Option<(u32, &str)>,
    theirs: Option<(u32, &str)>,
    is_resolved: bool,
    is_active: bool,
    hovered: Option<&HoveredGutterBlock>,
    row_h: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let v = compute_conflict_row_visual(block_id, is_resolved, hovered, p);
    let top = |f: Option<Hsla>| is_block_start.then_some(f).flatten();
    let bot = |f: Option<Hsla>| is_block_end.then_some(f).flatten();

    let o_cell = render_cs_pane_cell(
        file_path,
        ours,
        v.ours_bg,
        empty_bg,
        v.ours_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        top(v.ours_frame),
        bot(v.ours_frame),
        p,
    );
    let m_cell = render_cs_pane_cell(
        file_path,
        merged,
        v.m_bg,
        empty_bg,
        v.m_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        top(v.m_frame),
        bot(v.m_frame),
        p,
    );
    let t_cell = render_cs_pane_cell(
        file_path,
        theirs,
        v.theirs_bg,
        empty_bg,
        v.theirs_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        top(v.theirs_frame),
        bot(v.theirs_frame),
        p,
    );
    let l_gutter = conflict_side_gutter(
        true,
        block_id,
        is_block_start,
        is_block_end,
        hovered,
        v.left_band,
        v.left_gutter_frame,
        p,
        cx,
    );
    let r_gutter = conflict_side_gutter(
        false,
        block_id,
        is_block_start,
        is_block_end,
        hovered,
        v.right_band,
        v.right_gutter_frame,
        p,
        cx,
    );
    let row_border = if is_active {
        color_to_hsla(p.diff_hunk_bg)
    } else {
        empty_bg
    };
    three_pane_row(
        SharedString::from(format!("cs-row-{idx}")),
        row_h,
        row_border,
        o_cell,
        l_gutter,
        m_cell,
        r_gutter,
        t_cell,
    )
}
