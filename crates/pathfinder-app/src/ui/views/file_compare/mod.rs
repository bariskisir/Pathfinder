mod body;
mod cells;
mod columns;
mod header;
mod hunk_row;
mod inline_strip;
mod layout;
mod plain_row;

pub(crate) use hunk_row::{render_fc_hunk_row, render_fc_info_row};
pub(crate) use layout::file_compare_change_count;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::OverviewRulerModel;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _,
};
use pathfinder_git::{DiffScope, FileDiff};
use std::rc::Rc;

pub(crate) struct FileCompareViewData {
    pub path: String,
    pub left_label: String,
    pub right_label: String,
    pub left_content: String,
    pub right_content: String,
    pub diffs: Vec<FileDiff>,
    pub scope: DiffScope,
    pub current_change_idx: usize,
    pub compact: bool,
    pub word_wrap: bool,
    pub editing_right: bool,
    pub overview_ruler: Rc<OverviewRulerModel>,
}

/// Full-Screen 2-Pane Zero-Gap Side-by-Side File Compare view with GPU Bezier connectors
/// and live in-place right-pane editing (preserving all syntax colors, diff highlights,
/// Bezier curves, block transfer buttons, and overview ruler while editing).
pub fn render_file_compare_view(
    app: &mut PathFinderApp,
    data: FileCompareViewData,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.editor_bg);
    let ignore_ws = app.settings.ignore_whitespace;
    let scroll_handle = app.file_compare_scroll_handle.clone();
    let pending_scroll = app.pending_file_compare_scroll.clone();
    let hovered = app.hovered_gutter_block.clone();
    let repo_root = app.active_tab().map(|t| t.repo.root().to_path_buf());

    let fd_opt = data.diffs.first();
    let additions = fd_opt.map(|d| d.additions).unwrap_or(0);
    let deletions = fd_opt.map(|d| d.deletions).unwrap_or(0);
    let is_binary = fd_opt.is_some_and(|d| d.is_binary);
    let can_edit_right = !is_binary
        && matches!(
            data.scope,
            DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead | DiffScope::IndexVsHead
        );
    let has_unsaved_edits = data.editing_right
        && app.code_editor_input.read(cx).value().as_ref() != data.right_content.as_str();
    let editing_right_line = if can_edit_right && data.editing_right {
        app.file_compare_editing_line
    } else {
        None
    };

    let truncated_notice = fd_opt.filter(|d| d.truncated).map(|d| {
        let shown = d.hunks.iter().map(|h| h.lines.len()).sum::<usize>();
        let shown_s = shown.to_string();
        let total_s = d.total_lines.to_string();
        cat.tf(
            "changes.truncated_notice",
            &[("shown", &shown_s), ("total", &total_s)],
        )
    });

    let no_changes_lbl = cat.t("compare.no_changes").to_string();
    let total_changes = if is_binary {
        0
    } else {
        file_compare_change_count(fd_opt)
    };
    let active_change_idx = if total_changes == 0 {
        0
    } else {
        data.current_change_idx.min(total_changes - 1)
    };

    let top_header = header::render_top_header(
        &data,
        additions,
        deletions,
        total_changes,
        active_change_idx,
        can_edit_right,
        has_unsaved_edits,
        ignore_ws,
        &no_changes_lbl,
        hovered.as_ref(),
        &p,
        &cat,
        cx,
    );
    let col_headers = columns::render_col_headers(&data, is_binary, can_edit_right, &p, &cat, cx);

    let bottom_strip = (!is_binary).then(|| {
        inline_strip::render_inline_diff_and_status(
            &data.path,
            &data.left_label,
            &data.right_label,
            fd_opt,
            active_change_idx,
            editing_right_line,
            additions,
            deletions,
            &p,
            &cat,
        )
    });

    let body_el: gpui_kit::AnyElement = if is_binary {
        columns::render_binary_body(&data.path, repo_root, &p, &cat)
    } else {
        let plain_layout = if fd_opt.is_some_and(|d| !d.hunks.is_empty()) {
            None
        } else {
            let live_right = if data.editing_right {
                app.code_editor_input.read(cx).value().to_string()
            } else {
                data.right_content.clone()
            };
            Some(layout::build_plain_compare_layout(
                &data.left_content,
                &live_right,
                data.word_wrap,
                app.last_viewport_width,
                app.settings.show_line_numbers,
                &no_changes_lbl,
            ))
        };
        body::render_diff_body(
            fd_opt,
            plain_layout,
            truncated_notice,
            data.path,
            data.scope,
            can_edit_right,
            data.editing_right,
            editing_right_line,
            data.word_wrap,
            total_changes,
            active_change_idx,
            &data.overview_ruler,
            scroll_handle,
            pending_scroll,
            &p,
            cx,
        )
    };

    div()
        .id("file-compare-view")
        .debug_selector(|| "file-compare-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(top_header)
        .child(col_headers)
        .child(body_el)
        .when_some(bottom_strip, gpui_kit::ParentElement::child)
}
