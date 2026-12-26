use crate::foundation::PathFinderPalette;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::DIFF_GUTTER_BTN_COL_W;
use gpui_kit::{Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled, Window, canvas, point, px};

#[derive(Clone, Copy)]
pub(crate) struct VisibleConnector {
    pub left_sy0: f32,
    pub left_sy1: f32,
    pub right_sy0: f32,
    pub right_sy1: f32,
    pub left_flat_w: f32,
    pub right_flat_w: f32,
    pub left_btn_count: u8,
    pub right_btn_count: u8,
    pub fill: Hsla,
    pub stroke: Hsla,
    pub is_hovered: bool,
}

pub(crate) fn compute_connector_x_stops(x0: f32, w: f32, left_flat_w: f32, right_flat_w: f32) -> (f32, f32) {
    let min_curve_w = 8.0_f32.min(w);
    let max_total_flat = (w - min_curve_w).max(0.0);
    let sum_flat = (left_flat_w.max(0.0) + right_flat_w.max(0.0)).max(0.0);
    let scale = if sum_flat > max_total_flat && sum_flat > 0.0 { max_total_flat / sum_flat } else { 1.0 };
    let lf = left_flat_w.max(0.0) * scale;
    let rf = right_flat_w.max(0.0) * scale;
    (x0 + lf, x0 + w - rf)
}

fn paint_vertical_divider(window: &mut Window, x: f32, y_top: f32, y_bot: f32, color: Hsla) {
    let height = y_bot - y_top;
    if height > 1.0 {
        let rect = Bounds { origin: point(px(x), px(y_top)), size: gpui_kit::size(px(1.0), px(height)) };
        window.paint_quad(gpui_kit::fill(rect, color));
    }
}

pub(crate) fn paint_bezier_gutter_canvas(
    connectors: Vec<VisibleConnector>,
    p: PathFinderPalette,
) -> impl IntoElement + use<> {
    canvas(
        |_bounds, _window, _cx| {},
        move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx| {
            let x0 = f32::from(bounds.origin.x);
            let y0 = f32::from(bounds.origin.y);
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let x1 = x0 + w;
            let mut border = color_to_hsla(p.border);
            border.a = if p.mode.is_dark() { 0.75 } else { 0.65 };

            window.paint_quad(gpui_kit::fill(bounds, color_to_hsla(p.editor_bg)));
            let left_sep = Bounds { origin: point(px(x0), px(y0)), size: gpui_kit::size(px(1.0), px(h)) };
            let right_sep = Bounds { origin: point(px(x1 - 1.0), px(y0)), size: gpui_kit::size(px(1.0), px(h)) };
            window.paint_quad(gpui_kit::fill(left_sep, border));
            window.paint_quad(gpui_kit::fill(right_sep, border));

            for conn in &connectors {
                let ly0 = y0 + conn.left_sy0;
                let ly1 = y0 + conn.left_sy1;
                let ry0 = y0 + conn.right_sy0;
                let ry1 = y0 + conn.right_sy1;
                let (xl, xr) = compute_connector_x_stops(x0, w, conn.left_flat_w, conn.right_flat_w);
                let cmid = (xl + xr) * 0.5;
                let sw = if conn.is_hovered { 1.6 } else { 1.0 };

                let mut fill_b = PathBuilder::fill();
                fill_b.move_to(point(px(x0), px(ly0)));
                fill_b.line_to(point(px(xl), px(ly0)));
                fill_b.cubic_bezier_to(point(px(xr), px(ry0)), point(px(cmid), px(ly0)), point(px(cmid), px(ry0)));
                fill_b.line_to(point(px(x1), px(ry0)));
                fill_b.line_to(point(px(x1), px(ry1)));
                fill_b.line_to(point(px(xr), px(ry1)));
                fill_b.cubic_bezier_to(point(px(xl), px(ly1)), point(px(cmid), px(ry1)), point(px(cmid), px(ly1)));
                fill_b.line_to(point(px(x0), px(ly1)));
                fill_b.close();
                if let Ok(path) = fill_b.build() {
                    window.paint_path(path, conn.fill);
                }

                for (ay, by) in [(ly0, ry0), (ly1, ry1)] {
                    let mut edge = PathBuilder::stroke(px(sw));
                    edge.move_to(point(px(x0), px(ay)));
                    edge.line_to(point(px(xl), px(ay)));
                    edge.cubic_bezier_to(point(px(xr), px(by)), point(px(cmid), px(ay)), point(px(cmid), px(by)));
                    edge.line_to(point(px(x1), px(by)));
                    if let Ok(path) = edge.build() {
                        window.paint_path(path, conn.stroke);
                    }
                }

                if conn.left_btn_count == 2 {
                    let mid_div = x0 + 1.0 + DIFF_GUTTER_BTN_COL_W;
                    let outer_div = x0 + 2.0 + DIFF_GUTTER_BTN_COL_W * 2.0;
                    paint_vertical_divider(window, mid_div, ly0, ly1, conn.stroke);
                    paint_vertical_divider(window, outer_div, ly0, ly1, conn.stroke);
                }
                if conn.right_btn_count == 2 {
                    let outer_div = x1 - 3.0 - DIFF_GUTTER_BTN_COL_W * 2.0;
                    let mid_div = x1 - 2.0 - DIFF_GUTTER_BTN_COL_W;
                    paint_vertical_divider(window, outer_div, ry0, ry1, conn.stroke);
                    paint_vertical_divider(window, mid_div, ry0, ry1, conn.stroke);
                }
            }
        },
    )
    .size_full()
}
