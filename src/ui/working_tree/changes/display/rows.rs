use crate::foundation::Catalog;
use crate::git::{DiffLine, DiffLineKind, FileDiff};
use crate::state::{DIFF_HUNK_HEIGHT, DIFF_LINE_HEIGHT};
use crate::ui::views::wrapped_text_height;
use gpui_kit::{Pixels, Size, px, size};
use std::collections::HashSet;

const CHANGES_UNIFIED_WRAP_COLS: usize = 104;

pub(super) enum DiffVirtualRow {
    HiddenGap { gap_idx: usize, hidden_count: u32 },
    UnifiedLine { h_idx: usize, l_idx: usize, line: DiffLine, selectable: bool, is_selected: bool, row_h: f32 },
    TruncatedNotice { text: String },
}

pub(super) fn build_unified_diff_rows(
    fd: &FileDiff,
    word_wrap: bool,
    is_wt: bool,
    interactive_hunks: bool,
    selected_lines: &HashSet<(usize, usize)>,
    cat: &Catalog,
) -> (Vec<DiffVirtualRow>, Vec<Size<Pixels>>) {
    let estimated = fd.hunks.iter().map(|h| h.lines.len() + 1).sum::<usize>() + 2;
    let mut rows = Vec::with_capacity(estimated);
    let mut row_sizes = Vec::with_capacity(estimated);
    let is_untracked_file = fd.is_new_file && fd.old_path == "/dev/null" && is_wt;

    for (h_idx, hunk) in fd.hunks.iter().enumerate() {
        let hidden_before = fd.hidden_lines_before_hunk(h_idx);
        if hidden_before > 0 {
            rows.push(DiffVirtualRow::HiddenGap { gap_idx: h_idx, hidden_count: hidden_before });
            row_sizes.push(size(px(0.0), px(DIFF_LINE_HEIGHT)));
        }

        for (l_idx, line) in hunk.lines.iter().enumerate() {
            let is_selected = selected_lines.contains(&(h_idx, l_idx));
            let selectable = interactive_hunks
                && !is_untracked_file
                && matches!(line.kind, DiffLineKind::Addition | DiffLineKind::Deletion);
            let row_h = wrapped_text_height(&line.content, CHANGES_UNIFIED_WRAP_COLS, word_wrap);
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

    let trailing_hidden = fd.hidden_lines_after_last_hunk();
    if trailing_hidden > 0 {
        rows.push(DiffVirtualRow::HiddenGap { gap_idx: fd.hunks.len(), hidden_count: trailing_hidden });
        row_sizes.push(size(px(0.0), px(DIFF_LINE_HEIGHT)));
    }

    if fd.truncated {
        let shown = fd.hunks.iter().map(|h| h.lines.len()).sum::<usize>();
        let shown_s = shown.to_string();
        let total_s = fd.total_lines.to_string();
        rows.push(DiffVirtualRow::TruncatedNotice {
            text: cat.tf("changes.truncated_notice", &[("shown", &shown_s), ("total", &total_s)]),
        });
        row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));
    }

    (rows, row_sizes)
}
