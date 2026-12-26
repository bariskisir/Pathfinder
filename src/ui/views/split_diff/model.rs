use crate::git::{DiffLine, DiffLineKind, FileDiff};
use crate::state::{DIFF_HUNK_HEIGHT, DIFF_LINE_HEIGHT};
use crate::ui::views::diff_gutter::{SplitBlockAction, SplitBlockKind};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone)]
pub(crate) struct SplitSideLine {
    pub y_top: f32,
    pub height: f32,
    pub line: DiffLine,
    pub block_id: Option<usize>,
    pub block_kind: Option<SplitBlockKind>,
    pub is_start: bool,
    pub is_end: bool,
    pub seam_top: Option<(usize, SplitBlockKind)>,
    pub seam_bottom: Option<(usize, SplitBlockKind)>,
}

#[derive(Clone)]
pub(crate) struct SplitConnectorBlock {
    pub action: SplitBlockAction,
    pub left_y0: f32,
    pub left_y1: f32,
    pub right_y0: f32,
    pub right_y1: f32,
    pub master_y0: f32,
    pub master_y1: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct ScrollAnchor {
    pub master_y: f32,
    pub left_y: f32,
    pub right_y: f32,
}

#[derive(Clone)]
pub(crate) struct SplitHunkLayout {
    pub h_idx: usize,
    pub header: String,
    pub hidden_before: u32,
    pub is_untracked_file: bool,
    pub y_top: f32,
    pub header_h: f32,
    pub body_y_top: f32,
    pub body_height: f32,
    pub left_total_h: f32,
    pub right_total_h: f32,
    pub left_lines: Vec<SplitSideLine>,
    pub right_lines: Vec<SplitSideLine>,
    pub blocks: Vec<SplitConnectorBlock>,
    pub anchors: Vec<ScrollAnchor>,
}

#[derive(Clone, Default)]
pub(crate) struct SplitDiffDoc {
    pub hunks: Vec<SplitHunkLayout>,
    pub trailing_gap: Option<(f32, u32)>,
    pub total_height: f32,
    pub max_content_px: f32,
    pub truncated_notice: Option<String>,
    pub block_lookup: Vec<(usize, usize)>,
}

pub(crate) fn file_diff_signature(
    fd: &FileDiff,
    is_wt: bool,
    is_file_compare: bool,
    selected_count: usize,
    truncated_notice: Option<&str>,
) -> u64 {
    let mut h = DefaultHasher::new();
    fd.old_path.hash(&mut h);
    fd.new_path.hash(&mut h);
    fd.is_new_file.hash(&mut h);
    fd.is_deleted_file.hash(&mut h);
    fd.additions.hash(&mut h);
    fd.deletions.hash(&mut h);
    fd.new_file_lines.hash(&mut h);
    is_wt.hash(&mut h);
    is_file_compare.hash(&mut h);
    selected_count.hash(&mut h);
    truncated_notice.hash(&mut h);
    fd.hunks.len().hash(&mut h);
    for hunk in &fd.hunks {
        hunk.header.hash(&mut h);
        hunk.lines.len().hash(&mut h);
        for l in &hunk.lines {
            std::mem::discriminant(&l.kind).hash(&mut h);
            l.content.hash(&mut h);
        }
    }
    h.finish()
}

pub(crate) fn count_split_blocks(fd: &FileDiff) -> usize {
    let mut count = 0usize;
    for hunk in &fd.hunks {
        let (mut i, n) = (0, hunk.lines.len());
        while i < n {
            if !matches!(hunk.lines[i].kind, DiffLineKind::Deletion | DiffLineKind::Addition) {
                i += 1;
                continue;
            }
            let (mut dels, mut adds) = (0usize, 0usize);
            while i < n && matches!(hunk.lines[i].kind, DiffLineKind::Deletion | DiffLineKind::Addition) {
                if hunk.lines[i].kind == DiffLineKind::Deletion {
                    dels += 1;
                } else {
                    adds += 1;
                }
                i += 1;
            }
            let common = dels.min(adds);
            count += usize::from(common > 0) + usize::from(adds > common) + usize::from(dels > common);
        }
    }
    count
}

pub(crate) fn build_split_diff_doc(
    fd: &FileDiff,
    cols_per_pane: usize,
    word_wrap: bool,
    is_wt: bool,
    is_file_compare: bool,
    truncated_notice: Option<String>,
) -> SplitDiffDoc {
    let mut hunks = Vec::with_capacity(fd.hunks.len());
    let mut block_lookup = Vec::new();
    let mut cursor_y = 0.0_f32;
    let mut max_content_px = 0.0_f32;
    let mut next_block_id = 0usize;
    let is_untracked = fd.is_new_file && fd.old_path == "/dev/null" && is_wt;
    let disp_path = fd.display_path();

    for (h_idx, hunk) in fd.hunks.iter().enumerate() {
        let hidden_before = if is_file_compare { 0 } else { fd.hidden_lines_before_hunk(h_idx) };
        let header_h = if is_file_compare {
            DIFF_HUNK_HEIGHT
        } else if hidden_before > 0 {
            DIFF_LINE_HEIGHT
        } else {
            0.0
        };
        let (layout, hunk_max_px) = super::builder::build_hunk_layout(
            hunk,
            h_idx,
            cursor_y,
            header_h,
            hidden_before,
            cols_per_pane,
            word_wrap,
            is_untracked,
            disp_path,
            &mut next_block_id,
            &mut block_lookup,
        );
        max_content_px = max_content_px.max(hunk_max_px);
        cursor_y = layout.body_y_top + layout.body_height;
        hunks.push(layout);
    }
    let trailing_hidden = if is_file_compare { 0 } else { fd.hidden_lines_after_last_hunk() };
    let trailing_gap = if trailing_hidden > 0 {
        let y = cursor_y;
        cursor_y += DIFF_LINE_HEIGHT;
        Some((y, trailing_hidden))
    } else {
        None
    };
    if truncated_notice.is_some() {
        cursor_y += DIFF_HUNK_HEIGHT;
    }
    SplitDiffDoc { hunks, trailing_gap, total_height: cursor_y, max_content_px, truncated_notice, block_lookup }
}
