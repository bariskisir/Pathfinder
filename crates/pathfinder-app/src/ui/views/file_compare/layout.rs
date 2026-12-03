use crate::state::DIFF_HUNK_HEIGHT;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use crate::ui::views::split_diff::count_split_blocks;
use crate::ui::views::{estimate_split_cols, wrapped_text_height};
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_git::FileDiff;

pub(super) enum FcPlainRow {
    PlainSideBySide {
        line_no: u32,
        left_text: Option<String>,
        right_text: Option<String>,
        row_h: f32,
    },
    InfoBanner {
        text: String,
        is_warning: bool,
    },
}

#[derive(Default)]
pub(super) struct PlainCompareLayout {
    pub rows: Vec<FcPlainRow>,
    pub row_sizes: Vec<Size<Pixels>>,
}

/// Builds the synchronized 2-pane row model when left and right have no diff hunks.
pub(super) fn build_plain_compare_layout(
    left_content: &str,
    right_content: &str,
    word_wrap: bool,
    viewport_width: f32,
    show_line_numbers: bool,
    no_changes_label: &str,
) -> PlainCompareLayout {
    let mut rows = vec![FcPlainRow::InfoBanner {
        text: no_changes_label.to_string(),
        is_warning: false,
    }];
    let mut row_sizes = vec![size(px(0.0), px(DIFF_HUNK_HEIGHT))];
    let cols = estimate_split_cols(viewport_width, show_line_numbers, 44.0, DIFF_GUTTER_WIDTH);

    let left_lines: Vec<&str> = left_content.lines().collect();
    let right_lines: Vec<&str> = right_content.lines().collect();
    let total = left_lines.len().max(right_lines.len()).min(4_000);
    for idx in 0..total {
        let l = left_lines
            .get(idx)
            .map(|s| s.strip_suffix('\r').unwrap_or(s).to_string());
        let r = right_lines
            .get(idx)
            .map(|s| s.strip_suffix('\r').unwrap_or(s).to_string());
        let lh = l
            .as_deref()
            .map(|s| wrapped_text_height(s, cols, word_wrap))
            .unwrap_or(19.0);
        let rh = r
            .as_deref()
            .map(|s| wrapped_text_height(s, cols, word_wrap))
            .unwrap_or(19.0);
        let row_h = lh.max(rh);
        rows.push(FcPlainRow::PlainSideBySide {
            line_no: (idx + 1) as u32,
            left_text: l,
            right_text: r,
            row_h,
        });
        row_sizes.push(size(px(0.0), px(row_h)));
    }
    PlainCompareLayout { rows, row_sizes }
}

/// Returns the exact count of navigable zero-gap change blocks in `FileCompare`.
pub(crate) fn file_compare_change_count(file_diff: Option<&FileDiff>) -> usize {
    file_diff.map(count_split_blocks).unwrap_or(0)
}
