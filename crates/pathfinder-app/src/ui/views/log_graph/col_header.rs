use crate::theme_bridge::color_to_hsla;
use gpui_kit::{IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_col_header(p: &PathFinderPalette, cat: &Catalog) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .h(px(22.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .bg(color_to_hsla(p.widget_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(div().flex_1().child(cat.t("log.col_graph_msg").to_string()))
        .child(
            div()
                .w(px(110.0))
                .child(cat.t("log.col_author").to_string()),
        )
        .child(div().w(px(62.0)).child(cat.t("log.col_commit").to_string()))
        .child(div().w(px(108.0)).child(cat.t("log.col_date").to_string()))
}
