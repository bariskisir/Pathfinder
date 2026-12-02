use crate::state::DIFF_HUNK_HEIGHT;
use crate::ui::views::{display_char_len, wrapped_line_height};
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_git::{DiffLine, DiffLineKind, DiffScope, FileDiff, to_split_rows};

const FC_SPLIT_WRAP_COLS: usize = 72;

pub(super) enum FcVirtualRow {
    HunkHeader {
        h_idx: usize,
        header: String,
        is_untracked_file: bool,
    },
    SplitLine {
        left: Option<DiffLine>,
        right: Option<DiffLine>,
        change_id: Option<usize>,
        row_h: f32,
    },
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

pub(super) struct FileCompareLayout {
    pub rows: Vec<FcVirtualRow>,
    pub row_sizes: Vec<Size<Pixels>>,
    pub change_row_indices: Vec<usize>,
}

impl FileCompareLayout {
    pub(super) fn empty() -> Self {
        Self {
            rows: Vec::new(),
            row_sizes: Vec::new(),
            change_row_indices: Vec::new(),
        }
    }
}

/// Builds the synchronized 2-pane virtual row model and exact row index of every
/// navigable change cluster (works identically in Compact and Full File modes).
pub(super) fn build_file_compare_layout(
    file_diff: Option<&FileDiff>,
    left_content: &str,
    right_content: &str,
    scope: &DiffScope,
    word_wrap: bool,
    no_changes_label: &str,
    truncated_notice: Option<String>,
) -> FileCompareLayout {
    let mut rows = Vec::new();
    let mut row_sizes = Vec::new();
    let mut change_row_indices = Vec::new();

    if let Some(fd) = file_diff
        && !fd.hunks.is_empty()
    {
        let is_wt = *scope == DiffScope::WorkingTreeVsIndex;
        let is_untracked = fd.is_new_file && fd.old_path == "/dev/null" && is_wt;
        let split_rows_all = to_split_rows(fd);
        let mut next_change_id = 0usize;

        for (h_idx, hunk) in fd.hunks.iter().enumerate() {
            rows.push(FcVirtualRow::HunkHeader {
                h_idx,
                header: hunk.header.clone(),
                is_untracked_file: is_untracked,
            });
            row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));

            let mut in_change_block = false;
            let mut active_block_id: Option<usize> = None;

            for sr in split_rows_all
                .iter()
                .filter(|r| r.hunk_index == h_idx && r.hunk_header.is_none())
            {
                let is_diff_row = sr
                    .left
                    .as_ref()
                    .is_some_and(|l| l.kind != DiffLineKind::Context)
                    || sr
                        .right
                        .as_ref()
                        .is_some_and(|r| r.kind != DiffLineKind::Context);

                if is_diff_row {
                    if !in_change_block {
                        let cid = next_change_id;
                        next_change_id += 1;
                        change_row_indices.push(rows.len());
                        active_block_id = Some(cid);
                        in_change_block = true;
                    }
                } else {
                    in_change_block = false;
                    active_block_id = None;
                }

                let left_len = sr
                    .left
                    .as_ref()
                    .map(|l| display_char_len(&l.content))
                    .unwrap_or(0);
                let right_len = sr
                    .right
                    .as_ref()
                    .map(|r| display_char_len(&r.content))
                    .unwrap_or(0);
                let row_h =
                    wrapped_line_height(left_len.max(right_len), FC_SPLIT_WRAP_COLS, word_wrap);

                rows.push(FcVirtualRow::SplitLine {
                    left: sr.left.clone(),
                    right: sr.right.clone(),
                    change_id: active_block_id,
                    row_h,
                });
                row_sizes.push(size(px(0.0), px(row_h)));
            }
        }

        if let Some(notice) = truncated_notice {
            rows.push(FcVirtualRow::InfoBanner {
                text: notice,
                is_warning: true,
            });
            row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));
        }

        return FileCompareLayout {
            rows,
            row_sizes,
            change_row_indices,
        };
    }

    rows.push(FcVirtualRow::InfoBanner {
        text: no_changes_label.to_string(),
        is_warning: false,
    });
    row_sizes.push(size(px(0.0), px(DIFF_HUNK_HEIGHT)));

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
        let max_len = l
            .as_deref()
            .map(display_char_len)
            .unwrap_or(0)
            .max(r.as_deref().map(display_char_len).unwrap_or(0));
        let row_h = wrapped_line_height(max_len, FC_SPLIT_WRAP_COLS, word_wrap);
        rows.push(FcVirtualRow::PlainSideBySide {
            line_no: (idx + 1) as u32,
            left_text: l,
            right_text: r,
            row_h,
        });
        row_sizes.push(size(px(0.0), px(row_h)));
    }

    FileCompareLayout {
        rows,
        row_sizes,
        change_row_indices,
    }
}

/// Computes the exact virtual row index for each change cluster in `FileCompare`
/// so `Prev Change` / `Next Change` can scroll directly to the active change.
pub(crate) fn file_compare_change_row_indices(
    file_diff: Option<&FileDiff>,
    scope: &DiffScope,
    word_wrap: bool,
) -> Vec<usize> {
    build_file_compare_layout(file_diff, "", "", scope, word_wrap, "", None).change_row_indices
}
