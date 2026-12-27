use super::model::{
    ScrollAnchor, SplitDiffDoc, SplitHunkLayout, SplitSideLine, build_split_diff_doc, file_diff_signature,
};
use super::{PendingSplitScroll, SplitScrollTarget};
use crate::git::FileDiff;
use gpui_kit::{GlobalElementId, ScrollHandle, ScrollStrategy, Window, px};
use std::cell::Cell;
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Default)]
struct CachedSplitDoc {
    sig: u64,
    cols: usize,
    word_wrap: bool,
    doc: Rc<SplitDiffDoc>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn cached_split_doc(
    global_id: &GlobalElementId,
    file_diff: &FileDiff,
    is_wt: bool,
    is_file_compare: bool,
    selected_lines: &HashSet<(usize, usize)>,
    truncated_notice: &Option<String>,
    cols: usize,
    live_wrap: bool,
    window: &mut Window,
) -> Rc<SplitDiffDoc> {
    let sig =
        file_diff_signature(file_diff, is_wt, is_file_compare, selected_lines.len(), truncated_notice.as_deref());
    window.with_element_state(global_id, |prev: Option<CachedSplitDoc>, _| {
        if let Some(c) = prev
            && c.sig == sig
            && c.cols == cols
            && c.word_wrap == live_wrap
        {
            let d = c.doc.clone();
            return (d, c);
        }
        let built = Rc::new(build_split_diff_doc(
            file_diff,
            cols,
            live_wrap,
            is_wt,
            is_file_compare,
            truncated_notice.clone(),
        ));
        let next = CachedSplitDoc { sig, cols, word_wrap: live_wrap, doc: built.clone() };
        (built, next)
    })
}

pub(crate) fn interp_hunk_scroll(hunk: &SplitHunkLayout, local_start: f32, slice_h: f32) -> (f32, f32) {
    let max_scroll = (hunk.body_height - slice_h).max(0.0);
    if max_scroll <= 0.5 || hunk.anchors.len() < 2 {
        return (0.0, 0.0);
    }
    let frac = (local_start / max_scroll).clamp(0.0, 1.0);
    let focus_offset = frac * slice_h;
    let master_focus = (local_start + focus_offset).clamp(0.0, hunk.body_height);
    let left_y = (interp_anchors(&hunk.anchors, master_focus, true) - focus_offset)
        .clamp(0.0, (hunk.left_total_h - slice_h).max(0.0));
    let right_y = (interp_anchors(&hunk.anchors, master_focus, false) - focus_offset)
        .clamp(0.0, (hunk.right_total_h - slice_h).max(0.0));
    (left_y, right_y)
}

fn interp_anchors(anchors: &[ScrollAnchor], target: f32, is_left: bool) -> f32 {
    let idx = anchors.partition_point(|a| a.master_y < target);
    if idx == 0 {
        return if is_left { anchors[0].left_y } else { anchors[0].right_y };
    }
    if idx >= anchors.len() {
        let last = anchors[anchors.len() - 1];
        return if is_left { last.left_y } else { last.right_y };
    }
    let a = anchors[idx - 1];
    let b = anchors[idx];
    let span = (b.master_y - a.master_y).max(0.001);
    let t = ((target - a.master_y) / span).clamp(0.0, 1.0);
    let (va, vb) = if is_left { (a.left_y, b.left_y) } else { (a.right_y, b.right_y) };
    va + (vb - va) * t
}

pub(crate) fn visible_line_range(lines: &[SplitSideLine], vis_start: f32, vis_end: f32) -> Range<usize> {
    let first = lines.partition_point(|l| l.y_top + l.height < vis_start);
    let last = lines.partition_point(|l| l.y_top <= vis_end);
    first..last.max(first)
}

pub(crate) fn compute_split_scroll_extents(
    vw: f32,
    vh: f32,
    show_ln: bool,
    line_no_w: f32,
    gutter_w: f32,
    live_wrap: bool,
    max_content_px: f32,
) -> (f32, f32) {
    let chrome = if show_ln { line_no_w } else { 6.0 } + 14.0;
    let pane_code_w = ((vw - 12.0 - gutter_w) * 0.5 - chrome).max(80.0);
    let extra_x = if live_wrap { 0.0 } else { (max_content_px - pane_code_w).max(0.0) };
    let eff_vh = if extra_x > 1.0 { (vh - 12.0).max(40.0) } else { vh };
    (extra_x, eff_vh)
}

pub(crate) fn sync_scroll_offsets(
    base_handle: &ScrollHandle,
    pending_scroll: Option<&Rc<Cell<Option<PendingSplitScroll>>>>,
    doc: &SplitDiffDoc,
    extra_x: f32,
    eff_vh: f32,
) -> (f32, f32) {
    let mut offset = base_handle.offset();
    if let Some(req) = pending_scroll.and_then(|c| c.take()) {
        offset.y = px(-resolve_pending_scroll(doc, req, eff_vh));
    }
    offset.x = px(f32::from(offset.x).clamp(-extra_x, 0.0));
    offset.y = px(f32::from(offset.y).clamp((eff_vh - doc.total_height).min(0.0), 0.0));
    if offset != base_handle.offset() {
        base_handle.set_offset(offset);
    }
    ((-f32::from(offset.x)).max(0.0), (-f32::from(offset.y)).max(0.0))
}

pub(crate) fn resolve_pending_scroll(doc: &SplitDiffDoc, req: PendingSplitScroll, vh: f32) -> f32 {
    match req.target {
        SplitScrollTarget::Line(idx, n, right) => {
            let Some(h) = doc.hunks.get(idx) else {
                return 0.0;
            };
            let lines = if right { &h.right_lines } else { &h.left_lines };
            let Some(line) = lines
                .iter()
                .find(|l| if right { l.line.new_lineno == Some(n) } else { l.line.old_lineno == Some(n) })
            else {
                return h.y_top;
            };
            let y = if let Some(i) = line.block_id.and_then(|id| doc.block_lookup.get(id)).map(|x| x.1)
                && let Some(block) = h.blocks.get(i)
            {
                block.master_y0 + line.y_top - if right { block.right_y0 } else { block.left_y0 }
            } else {
                let pos = |a: &ScrollAnchor| if right { a.right_y } else { a.left_y };
                h.anchors
                    .iter()
                    .rev()
                    .find(|a| pos(a) <= line.y_top)
                    .map_or(line.y_top, |a| a.master_y + line.y_top - pos(a))
            };
            (h.body_y_top + y - vh * 0.5).max(0.0)
        }
        SplitScrollTarget::Top => 0.0,
        SplitScrollTarget::Hunk(h_idx) => doc.hunks.get(h_idx).map(|h| h.y_top).unwrap_or(0.0),
        SplitScrollTarget::Block(block_idx) => {
            let Some(&(h_idx, local_idx)) = doc.block_lookup.get(block_idx) else {
                return 0.0;
            };
            let Some(hunk) = doc.hunks.get(h_idx) else {
                return 0.0;
            };
            let Some(blk) = hunk.blocks.get(local_idx) else {
                return hunk.y_top;
            };
            let mid = hunk.body_y_top + (blk.master_y0 + blk.master_y1) * 0.5;
            match req.strategy {
                ScrollStrategy::Center => (mid - vh * 0.5).max(0.0),
                _ => (hunk.body_y_top + blk.master_y0).max(0.0),
            }
        }
    }
}
