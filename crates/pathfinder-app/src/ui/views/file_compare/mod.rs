mod action_bar;
mod body;
mod cells;
mod columns;
mod header;
mod hunk_row;
mod layout;
mod line_rows;

pub(crate) use layout::file_compare_change_row_indices;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::OverviewRulerModel;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div};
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
    pub overview_ruler: Rc<OverviewRulerModel>,
}

/// Full-Screen 2-Pane Side-by-Side File Compare view (unified visual design with 3-Way Conflict Solver).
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
    let repo_root = app.active_tab().map(|t| t.repo.root().to_path_buf());

    let fd_opt = data.diffs.first();
    let additions = fd_opt.map(|d| d.additions).unwrap_or(0);
    let deletions = fd_opt.map(|d| d.deletions).unwrap_or(0);
    let is_binary = fd_opt.is_some_and(|d| d.is_binary);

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
    let layout = if is_binary {
        layout::FileCompareLayout::empty()
    } else {
        layout::build_file_compare_layout(
            fd_opt,
            &data.left_content,
            &data.right_content,
            &data.scope,
            data.word_wrap,
            &no_changes_lbl,
            truncated_notice,
        )
    };

    let total_changes = layout.change_row_indices.len();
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
        ignore_ws,
        &no_changes_lbl,
        &p,
        &cat,
        cx,
    );
    let col_headers = columns::render_col_headers(&data, is_binary, &p, &cat);

    let body_el: gpui_kit::AnyElement = if is_binary {
        columns::render_binary_body(&data.path, repo_root, &p, &cat)
    } else {
        body::render_diff_body(
            layout,
            data.path,
            data.scope,
            data.word_wrap,
            total_changes,
            active_change_idx,
            &data.overview_ruler,
            scroll_handle,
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
}
