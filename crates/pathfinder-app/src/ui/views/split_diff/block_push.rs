use super::model::{ScrollAnchor, SplitConnectorBlock, SplitSideLine};
use crate::ui::views::diff_gutter::{SplitBlockAction, SplitBlockKind};
use crate::ui::views::{display_char_len, wrapped_text_height};
use pathfinder_git::DiffLine;

pub(super) struct HunkBuilder<'a> {
    pub h_idx: usize,
    pub cols: usize,
    pub word_wrap: bool,
    pub is_untracked: bool,
    pub disp_path: &'a str,
    pub left_lines: Vec<SplitSideLine>,
    pub right_lines: Vec<SplitSideLine>,
    pub blocks: Vec<SplitConnectorBlock>,
    pub anchors: Vec<ScrollAnchor>,
    pub ly: f32,
    pub ry: f32,
    pub my: f32,
    pub max_line_px: f32,
    pub pend_l_seam: Option<(usize, SplitBlockKind)>,
    pub pend_r_seam: Option<(usize, SplitBlockKind)>,
}

impl<'a> HunkBuilder<'a> {
    pub(super) fn make_line(
        y_top: f32,
        height: f32,
        line: &DiffLine,
        meta: Option<(usize, SplitBlockKind, bool, bool)>,
        seam_top: Option<(usize, SplitBlockKind)>,
    ) -> SplitSideLine {
        let (block_id, block_kind, is_start, is_end) = match meta {
            Some((id, k, s, e)) => (Some(id), Some(k), s, e),
            None => (None, None, false, false),
        };
        SplitSideLine {
            y_top,
            height,
            line: line.clone(),
            block_id,
            block_kind,
            is_start,
            is_end,
            seam_top,
            seam_bottom: None,
        }
    }

    fn track_width(&mut self, content: &str) {
        let px_w = (display_char_len(content) as f32) * 7.2 + 24.0;
        if px_w > self.max_line_px {
            self.max_line_px = px_w;
        }
    }

    pub(super) fn push_context(&mut self, line: &DiffLine) {
        self.track_width(&line.content);
        let h = wrapped_text_height(&line.content, self.cols, self.word_wrap);
        let l_seam = self.pend_l_seam.take();
        let r_seam = self.pend_r_seam.take();
        self.left_lines
            .push(Self::make_line(self.ly, h, line, None, l_seam));
        self.right_lines
            .push(Self::make_line(self.ry, h, line, None, r_seam));
        self.ly += h;
        self.ry += h;
        self.my += h;
        self.anchors.push(ScrollAnchor {
            master_y: self.my,
            left_y: self.ly,
            right_y: self.ry,
        });
    }

    pub(super) fn push_block(
        &mut self,
        kind: SplitBlockKind,
        dels: &[(usize, &DiffLine)],
        adds: &[(usize, &DiffLine)],
        next_block_id: &mut usize,
        block_lookup: &mut Vec<(usize, usize)>,
    ) {
        let bid = *next_block_id;
        *next_block_id += 1;
        let (ly0, ry0, my0) = (self.ly, self.ry, self.my);
        let mut line_indices = Vec::with_capacity(dels.len() + adds.len());

        for (pos, &(idx, line)) in dels.iter().enumerate() {
            line_indices.push(idx);
            self.track_width(&line.content);
            let h = wrapped_text_height(&line.content, self.cols, self.word_wrap);
            let seam = self.pend_l_seam.take();
            let meta = Some((bid, kind, pos == 0, pos + 1 == dels.len()));
            self.left_lines
                .push(Self::make_line(self.ly, h, line, meta, seam));
            self.ly += h;
        }
        for (pos, &(idx, line)) in adds.iter().enumerate() {
            line_indices.push(idx);
            self.track_width(&line.content);
            let h = wrapped_text_height(&line.content, self.cols, self.word_wrap);
            let seam = self.pend_r_seam.take();
            let meta = Some((bid, kind, pos == 0, pos + 1 == adds.len()));
            self.right_lines
                .push(Self::make_line(self.ry, h, line, meta, seam));
            self.ry += h;
        }
        if dels.is_empty() {
            if let Some(prev) = self.left_lines.last_mut() {
                prev.seam_bottom = Some((bid, kind));
            } else {
                self.pend_l_seam = Some((bid, kind));
            }
        }
        if adds.is_empty() {
            if let Some(prev) = self.right_lines.last_mut() {
                prev.seam_bottom = Some((bid, kind));
            } else {
                self.pend_r_seam = Some((bid, kind));
            }
        }

        self.my += (self.ly - ly0).max(self.ry - ry0);
        self.anchors.push(ScrollAnchor {
            master_y: self.my,
            left_y: self.ly,
            right_y: self.ry,
        });
        let line_count = line_indices.len().max(1);
        block_lookup.push((self.h_idx, self.blocks.len()));
        self.blocks.push(SplitConnectorBlock {
            action: SplitBlockAction {
                block_id: bid,
                hunk_idx: self.h_idx,
                line_indices,
                kind,
                is_untracked_file: self.is_untracked,
                file_path: self.disp_path.to_string(),
                line_count,
            },
            left_y0: ly0,
            left_y1: self.ly,
            right_y0: ry0,
            right_y1: self.ry,
            master_y0: my0,
            master_y1: self.my,
        });
    }
}
