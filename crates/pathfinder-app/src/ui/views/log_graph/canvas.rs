use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Bounds, IntoElement, PathBuilder, Pixels, Styled, Window, canvas, point, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::GraphRow;

/// Paints GPU-accelerated commit graph lanes, parent curves, and commit circles via GPUI `canvas`.
pub(crate) fn paint_graph_lane_cell(
    row: GraphRow,
    palette: PathFinderPalette,
    is_selected: bool,
) -> impl IntoElement + use<> {
    canvas(
        |_bounds, _window, _cx| {},
        move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx| {
            let lane_spacing = 14.0_f32;
            let base_x = f32::from(bounds.origin.x) + 10.0;
            let top_y = f32::from(bounds.origin.y);
            let mid_y = top_y + f32::from(bounds.size.height) * 0.5;
            let bot_y = top_y + f32::from(bounds.size.height);

            let lane_color =
                |idx: usize| color_to_hsla(palette.graph_lanes[idx % palette.graph_lanes.len()]);

            for &(col, color_idx) in &row.passing_lanes {
                let x = base_x + (col as f32) * lane_spacing;
                let mut builder = PathBuilder::stroke(px(1.8));
                builder.move_to(point(px(x), px(top_y)));
                builder.line_to(point(px(x), px(bot_y)));
                if let Ok(path) = builder.build() {
                    window.paint_path(path, lane_color(color_idx));
                }
            }

            let cx_node = base_x + (row.column as f32) * lane_spacing;
            let mut in_main = PathBuilder::stroke(px(1.8));
            in_main.move_to(point(px(cx_node), px(top_y)));
            in_main.line_to(point(px(cx_node), px(mid_y)));
            if let Ok(path) = in_main.build() {
                window.paint_path(path, lane_color(row.color_idx));
            }

            for &(col, color_idx) in &row.collapsing_lanes {
                let x = base_x + (col as f32) * lane_spacing;
                let mut builder = PathBuilder::stroke(px(1.8));
                builder.move_to(point(px(x), px(top_y)));
                builder.curve_to(point(px(cx_node), px(mid_y)), point(px(x), px(mid_y)));
                if let Ok(path) = builder.build() {
                    window.paint_path(path, lane_color(color_idx));
                }
            }

            for edge in &row.edges_to_parents {
                let from_x = base_x + (edge.from_col as f32) * lane_spacing;
                let to_x = base_x + (edge.to_col as f32) * lane_spacing;
                let mut builder = PathBuilder::stroke(px(1.8));
                builder.move_to(point(px(from_x), px(mid_y)));
                if edge.from_col == edge.to_col {
                    builder.line_to(point(px(to_x), px(bot_y)));
                } else {
                    builder.curve_to(point(px(to_x), px(bot_y)), point(px(to_x), px(mid_y)));
                }
                if let Ok(path) = builder.build() {
                    window.paint_path(path, lane_color(edge.color_idx));
                }
            }

            let node_r = if row.commit.unpushed {
                4.6_f32
            } else {
                4.2_f32
            };
            let node_bounds = Bounds {
                origin: point(px(cx_node - node_r), px(mid_y - node_r)),
                size: gpui_kit::size(px(node_r * 2.0), px(node_r * 2.0)),
            };
            window.paint_quad(
                gpui_kit::fill(node_bounds, lane_color(row.color_idx)).corner_radii(px(node_r)),
            );
            if row.commit.unpushed {
                let inner_r = 2.4_f32;
                let inner_bg = if is_selected {
                    color_to_hsla(palette.list_active_selection_bg)
                } else {
                    color_to_hsla(palette.editor_bg)
                };
                let inner_bounds = Bounds {
                    origin: point(px(cx_node - inner_r), px(mid_y - inner_r)),
                    size: gpui_kit::size(px(inner_r * 2.0), px(inner_r * 2.0)),
                };
                window.paint_quad(gpui_kit::fill(inner_bounds, inner_bg).corner_radii(px(inner_r)));
            }
        },
    )
    .size_full()
}
