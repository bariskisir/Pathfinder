use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled, Window, canvas, point, px};
use pathfinder_core::PathFinderPalette;

#[derive(Clone, Copy)]
pub(crate) struct VisibleConnector {
    pub left_sy0: f32,
    pub left_sy1: f32,
    pub right_sy0: f32,
    pub right_sy1: f32,
    pub fill: Hsla,
    pub stroke: Hsla,
    pub is_hovered: bool,
}

/// Paints GPU-accelerated smooth cubic Bezier S-curve ribbons and borders connecting
/// Left and Right change intervals in the center gutter.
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
            let mid_x = x0 + w * 0.5;
            let mut border = color_to_hsla(p.border);
            border.a = if p.mode.is_dark() { 0.75 } else { 0.65 };

            window.paint_quad(gpui_kit::fill(bounds, color_to_hsla(p.editor_bg)));
            let left_sep = Bounds {
                origin: point(px(x0), px(y0)),
                size: gpui_kit::size(px(1.0), px(h)),
            };
            let right_sep = Bounds {
                origin: point(px(x1 - 1.0), px(y0)),
                size: gpui_kit::size(px(1.0), px(h)),
            };
            window.paint_quad(gpui_kit::fill(left_sep, border));
            window.paint_quad(gpui_kit::fill(right_sep, border));

            for conn in &connectors {
                let ly0 = y0 + conn.left_sy0;
                let ly1 = y0 + conn.left_sy1;
                let ry0 = y0 + conn.right_sy0;
                let ry1 = y0 + conn.right_sy1;
                let sw = if conn.is_hovered { 1.6 } else { 1.0 };

                let mut fill_b = PathBuilder::fill();
                fill_b.move_to(point(px(x0), px(ly0)));
                fill_b.cubic_bezier_to(
                    point(px(x1), px(ry0)),
                    point(px(mid_x), px(ly0)),
                    point(px(mid_x), px(ry0)),
                );
                fill_b.line_to(point(px(x1), px(ry1)));
                fill_b.cubic_bezier_to(
                    point(px(x0), px(ly1)),
                    point(px(mid_x), px(ry1)),
                    point(px(mid_x), px(ly1)),
                );
                fill_b.close();
                if let Ok(path) = fill_b.build() {
                    window.paint_path(path, conn.fill);
                }

                for (ay, by) in [(ly0, ry0), (ly1, ry1)] {
                    let mut edge = PathBuilder::stroke(px(sw));
                    edge.move_to(point(px(x0), px(ay)));
                    edge.cubic_bezier_to(
                        point(px(x1), px(by)),
                        point(px(mid_x), px(ay)),
                        point(px(mid_x), px(by)),
                    );
                    if let Ok(path) = edge.build() {
                        window.paint_path(path, conn.stroke);
                    }
                }
            }
        },
    )
    .size_full()
}
