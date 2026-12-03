use super::block_push::HunkBuilder;
use super::model::{ScrollAnchor, SplitHunkLayout};
use crate::state::{DIFF_HUNK_HEIGHT, DIFF_LINE_HEIGHT};
use crate::ui::views::diff_gutter::SplitBlockKind;
use pathfinder_git::{DiffHunk, DiffLineKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_hunk_layout(
    hunk: &DiffHunk,
    h_idx: usize,
    y_top: f32,
    cols: usize,
    word_wrap: bool,
    is_untracked: bool,
    untracked_path: &str,
    disp_path: &str,
    sel_count: usize,
    next_block_id: &mut usize,
    block_lookup: &mut Vec<(usize, usize)>,
) -> (SplitHunkLayout, f32) {
    let mut b = HunkBuilder {
        h_idx,
        cols,
        word_wrap,
        is_untracked,
        disp_path,
        left_lines: Vec::new(),
        right_lines: Vec::new(),
        blocks: Vec::new(),
        anchors: vec![ScrollAnchor {
            master_y: 0.0,
            left_y: 0.0,
            right_y: 0.0,
        }],
        ly: 0.0,
        ry: 0.0,
        my: 0.0,
        max_line_px: 0.0,
        pend_l_seam: None,
        pend_r_seam: None,
    };

    let (mut i, n) = (0, hunk.lines.len());
    while i < n {
        match hunk.lines[i].kind {
            DiffLineKind::NoNewline => i += 1,
            DiffLineKind::Context => {
                b.push_context(&hunk.lines[i]);
                i += 1;
            }
            DiffLineKind::Deletion | DiffLineKind::Addition => {
                let (mut dels, mut adds) = (Vec::new(), Vec::new());
                while i < n
                    && matches!(
                        hunk.lines[i].kind,
                        DiffLineKind::Deletion | DiffLineKind::Addition
                    )
                {
                    if hunk.lines[i].kind == DiffLineKind::Deletion {
                        dels.push((i, &hunk.lines[i]));
                    } else {
                        adds.push((i, &hunk.lines[i]));
                    }
                    i += 1;
                }
                let common = dels.len().min(adds.len());
                if common > 0 {
                    b.push_block(
                        SplitBlockKind::Modified,
                        &dels[..common],
                        &adds[..common],
                        next_block_id,
                        block_lookup,
                    );
                }
                if adds.len() > common {
                    b.push_block(
                        SplitBlockKind::PureAddition,
                        &[],
                        &adds[common..],
                        next_block_id,
                        block_lookup,
                    );
                }
                if dels.len() > common {
                    b.push_block(
                        SplitBlockKind::PureDeletion,
                        &dels[common..],
                        &[],
                        next_block_id,
                        block_lookup,
                    );
                }
            }
        }
    }

    let body_height = b.ly.max(b.ry).max(DIFF_LINE_HEIGHT);
    if b.my > body_height && b.my > 0.0 {
        let scale = body_height / b.my;
        for a in &mut b.anchors {
            a.master_y *= scale;
        }
        for blk in &mut b.blocks {
            blk.master_y0 *= scale;
            blk.master_y1 *= scale;
        }
    }

    (
        SplitHunkLayout {
            h_idx,
            header: hunk.header.clone(),
            is_untracked_file: is_untracked,
            untracked_path: untracked_path.to_string(),
            sel_count,
            y_top,
            header_h: DIFF_HUNK_HEIGHT,
            body_y_top: y_top + DIFF_HUNK_HEIGHT,
            body_height,
            left_total_h: b.ly,
            right_total_h: b.ry,
            left_lines: b.left_lines,
            right_lines: b.right_lines,
            blocks: b.blocks,
            anchors: b.anchors,
        },
        b.max_line_px,
    )
}
