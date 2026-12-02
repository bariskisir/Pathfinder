use crate::state::DIFF_HUNK_HEIGHT;
use crate::ui::views::{display_char_len, wrapped_line_height};
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_core::{Catalog, DiffViewMode};
use pathfinder_git::{DiffLine, DiffLineKind, FileDiff, to_split_rows};
use std::collections::HashSet;

const CHANGES_UNIFIED_WRAP_COLS: usize = 104;
const CHANGES_SPLIT_WRAP_COLS: usize = 52;

pub(super) enum DiffVirtualRow {
    HunkHeader {
        h_idx: usize,
        header: String,
        sel_count_in_hunk: usize,
        is_untracked_file: bool,
        untracked_path: String,
    },
    UnifiedLine {
        h_idx: usize,
        l_idx: usize,
        line: DiffLine,
        selectable: bool,
        is_selected: bool,
        row_h: f32,
    },
    SplitLine {
        left: Option<DiffLine>,
        right: Option<DiffLine>,
        row_h: f32,
    },
    TruncatedNotice {
        text: String,
    },
}

pub(super) fn build_diff_rows(
    fd: &FileDiff,
    mode: DiffViewMode,
    word_wrap: bool,
    is_wt: bool,
    interactive_hunks: bool,
    selected_lines: &HashSet<(usize, usize)>,
    cat: &Catalog,
) -> (Vec<DiffVirtualRow>, Vec<Size<Pixels>>) {
    let split_rows_all = if mode == DiffViewMode::Split {
        to_split_rows(fd)
    } else {
        Vec::new()
    };

    let estimated = fd.hunks.iter().map(|h| h.lines.len() + 1).sum::<usize>() + 1;
    let mut rows = Vec::with_capacity(estimated);
    let mut row_sizes = Vec::with_capacity(estimated);

    for (h_idx, hunk) in fd.hunks.iter().enumerate() {
        let sel_count_in_hunk = selected_lines.iter().filter(|(h, _)| *h == h_idx).count();
        let is_untracked_file = fd.is_new_file && fd.old_path == "/dev/null" && is_wt;
        rows.push(DiffVirtualRow::HunkHeader {
            h_idx,
            header: hunk.header.clone(),
            sel_count_in_hunk,
            is_untracked_file,
            untracked_path: fd.new_path.clone(),
        });
        row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));

        match mode {
            DiffViewMode::Unified => {
                for (l_idx, line) in hunk.lines.iter().enumerate() {
                    let is_selected = selected_lines.contains(&(h_idx, l_idx));
                    let selectable = interactive_hunks
                        && !is_untracked_file
                        && matches!(line.kind, DiffLineKind::Addition | DiffLineKind::Deletion);
                    let row_h = wrapped_line_height(
                        display_char_len(&line.content),
                        CHANGES_UNIFIED_WRAP_COLS,
                        word_wrap,
                    );
                    rows.push(DiffVirtualRow::UnifiedLine {
                        h_idx,
                        l_idx,
                        line: line.clone(),
                        selectable,
                        is_selected,
                        row_h,
                    });
                    row_sizes.push(size(px(0.0), px(row_h)));
                }
            }
            DiffViewMode::Split => {
                for sr in split_rows_all
                    .iter()
                    .filter(|r| r.hunk_index == h_idx && r.hunk_header.is_none())
                {
                    let left_len = sr
                        .left
                        .as_ref()
                        .map(|l| display_char_len(&l.content))
                        .unwrap_or(0);
                    let right_len = sr
                        .right
                        .as_ref()
                        .map(|l| display_char_len(&l.content))
                        .unwrap_or(0);
                    let row_h = wrapped_line_height(
                        left_len.max(right_len),
                        CHANGES_SPLIT_WRAP_COLS,
                        word_wrap,
                    );
                    rows.push(DiffVirtualRow::SplitLine {
                        left: sr.left.clone(),
                        right: sr.right.clone(),
                        row_h,
                    });
                    row_sizes.push(size(px(0.0), px(row_h)));
                }
            }
        }
    }

    if fd.truncated {
        let shown = fd.hunks.iter().map(|h| h.lines.len()).sum::<usize>();
        let shown_s = shown.to_string();
        let total_s = fd.total_lines.to_string();
        rows.push(DiffVirtualRow::TruncatedNotice {
            text: cat.tf(
                "changes.truncated_notice",
                &[("shown", &shown_s), ("total", &total_s)],
            ),
        });
        row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));
    }

    (rows, row_sizes)
}
