use super::cell::{render_cs_pane_cell, three_pane_row};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::SharedString;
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

    let o_cell = render_cs_pane_cell(
        file_path,
        Some((ours_no, text)),
        bg,
        empty_bg,
        clear,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let m_cell = render_cs_pane_cell(
        file_path,
        Some((merged_no, text)),
        bg,
        empty_bg,
        clear,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let t_cell = render_cs_pane_cell(
        file_path,
        Some((theirs_no, text)),
        bg,
        empty_bg,
        clear,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );

    three_pane_row(
        SharedString::from(format!("cs-ctx-{idx}")),
        row_h,
        empty_bg,
        border,
        o_cell,
        m_cell,
        t_cell,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_conflict_line_row(
    idx: usize,
    file_path: &str,
    ours: Option<(u32, &str)>,
    merged: Option<(u32, &str)>,
    theirs: Option<(u32, &str)>,
    is_resolved: bool,
    is_active: bool,
    row_h: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let ours_bg = color_to_hsla(p.merge_current_content_bg);
    let ours_gutter = color_to_hsla(p.merge_current_header_bg);
    let theirs_gutter = color_to_hsla(p.graph_ref_remote);
    let mut theirs_bg = theirs_gutter;
    theirs_bg.a = if p.mode.is_dark() { 0.22 } else { 0.14 };

    let m_bg = if is_resolved {
        color_to_hsla(p.diff_inserted_line_bg)
    } else {
        color_to_hsla(p.diff_removed_line_bg)
    };
    let m_gutter = if is_resolved {
        color_to_hsla(p.gutter_added)
    } else {
        color_to_hsla(p.git_conflict)
    };

    let o_cell = render_cs_pane_cell(
        file_path,
        ours,
        ours_bg,
        empty_bg,
        ours_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let m_cell = render_cs_pane_cell(
        file_path,
        merged,
        m_bg,
        empty_bg,
        m_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );
    let t_cell = render_cs_pane_cell(
        file_path,
        theirs,
        theirs_bg,
        empty_bg,
        theirs_gutter,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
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
        border,
        o_cell,
        m_cell,
        t_cell,
    )
}
