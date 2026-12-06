use super::SplitDiffConfig;
use super::bezier::{VisibleConnector, paint_bezier_gutter_canvas};
use super::buttons::render_block_gutter_overlay;
use super::cells::render_side_line_cell;
use super::model::SplitHunkLayout;
use super::palette::compute_split_block_palette;
use super::scroll_sync::{interp_hunk_scroll, visible_line_range};
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::ui::views::diff_gutter::{DIFF_GUTTER_WIDTH, SplitBlockKind};
use gpui_kit::component::input::InputState;
use gpui_kit::{Context, Entity, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

/// Renders the clipped 3-column visible body slice (`Left | Bezier Center | Right`)
/// for a single diff hunk with zero blank rows and synchronized horizontal scroll.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_hunk_body_slice(
    hunk: &SplitHunkLayout,
    slice_top: f32,
    slice_h: f32,
    local_start: f32,
    scroll_x: f32,
    right_code_origin_x: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    cfg: &SplitDiffConfig,
    hovered: Option<&HoveredGutterBlock>,
    inline_input: Option<&Entity<InputState>>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let (l_orig, r_orig) = interp_hunk_scroll(hunk, local_start, slice_h);

    let mut left_col = div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .relative()
        .overflow_hidden();
    let l_range = visible_line_range(&hunk.left_lines, l_orig - 30.0, l_orig + slice_h + 30.0);
    for idx in l_range {
        let item = &hunk.left_lines[idx];
        left_col = left_col.child(render_side_line_cell(
            format!("{}-left-cell-{}-{}", cfg.prefix, hunk.h_idx, idx),
            &cfg.file_path,
            item,
            item.y_top - l_orig,
            scroll_x,
            0.0,
            true,
            cfg.prefix,
            cfg.active_change_idx,
            hovered,
            false,
            None,
            word_wrap,
            show_line_numbers,
            cfg.line_no_w,
            p,
            cx,
        ));
    }

    let mut right_col = div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .relative()
        .overflow_hidden();
    let r_range = visible_line_range(&hunk.right_lines, r_orig - 30.0, r_orig + slice_h + 30.0);
    for idx in r_range {
        let item = &hunk.right_lines[idx];
        let is_editing_this = cfg
            .editing_right_line
            .is_some_and(|ed| item.line.new_lineno.is_some_and(|n| (n as usize) == ed + 1));
        right_col = right_col.child(render_side_line_cell(
            format!("{}-right-cell-{}-{}", cfg.prefix, hunk.h_idx, idx),
            &cfg.file_path,
            item,
            item.y_top - r_orig,
            scroll_x,
            right_code_origin_x,
            false,
            cfg.prefix,
            cfg.active_change_idx,
            hovered,
            cfg.can_edit_right,
            is_editing_this.then_some(inline_input).flatten(),
            word_wrap,
            show_line_numbers,
            cfg.line_no_w,
            p,
            cx,
        ));
    }

    let mut connectors = Vec::new();
    let mut btn_overlays = Vec::new();
    let mut last_btn_bot = 0.0_f32;
    for blk in &hunk.blocks {
        let (lsy0, lsy1) = (blk.left_y0 - l_orig, blk.left_y1 - l_orig);
        let (rsy0, rsy1) = (blk.right_y0 - r_orig, blk.right_y1 - r_orig);
        if lsy1.max(rsy1) < -24.0 || lsy0.min(rsy0) > slice_h + 24.0 {
            continue;
        }
        let bid = blk.action.block_id;
        let hov_act = hovered
            .filter(|h| h.prefix == cfg.prefix && h.block_id == bid)
            .map(|h| h.action);
        let bp = compute_split_block_palette(
            blk.action.kind,
            cfg.active_change_idx == Some(bid),
            hov_act,
            p,
        );
        connectors.push(VisibleConnector {
            left_sy0: lsy0,
            left_sy1: lsy1,
            right_sy0: rsy0,
            right_sy1: rsy1,
            fill: bp.ribbon_fill,
            stroke: bp.stroke,
            is_hovered: bp.is_hovered,
        });
        if cfg.interactive && (cfg.is_wt || cfg.is_staged) {
            let (ay0, ay1) = if blk.action.kind == SplitBlockKind::PureDeletion {
                (lsy0, lsy1)
            } else {
                (rsy0, rsy1)
            };
            let (vis_a, vis_b) = (ay0.max(0.0), ay1.min(slice_h));
            if vis_b > vis_a + 1.0 {
                let raw = if vis_b - vis_a > 54.0 {
                    vis_a + 1.0
                } else {
                    (vis_a + vis_b) * 0.5 - 8.5
                };
                let btn_y = raw.clamp(0.0, (slice_h - 17.0).max(0.0)).max(last_btn_bot);
                if btn_y + 17.0 <= slice_h + 2.0 {
                    last_btn_bot = btn_y + 18.0;
                    btn_overlays.push(render_block_gutter_overlay(
                        cfg.prefix,
                        blk,
                        btn_y,
                        hovered,
                        cfg.is_wt,
                        cfg.is_staged,
                        cfg.is_file_compare,
                        p,
                        cx,
                    ));
                }
            }
        }
    }

    let center_col = div()
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .relative()
        .overflow_hidden()
        .child(paint_bezier_gutter_canvas(connectors, p.clone()))
        .children(btn_overlays);

    div()
        .absolute()
        .top(px(slice_top))
        .left(px(0.0))
        .right(px(12.0))
        .h(px(slice_h))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .child(left_col)
        .child(center_col)
        .child(right_col)
        .into_any_element()
}
