use crate::state::HoveredGutterBlock;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use gpui_kit::{IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_changes_header_bar(
    header_title: String,
    hovered: Option<&HoveredGutterBlock>,
    ctrl_slot: gpui_kit::AnyElement,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let hover_hint = render_gutter_hover_hint(hovered, &["ch"], "ch-gutter-hover-hint", p, cat);

    div()
        .h(px(25.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .bg(color_to_hsla(p.widget_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(color_to_hsla(p.sidebar_fg))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .overflow_hidden()
                .child(div().whitespace_nowrap().child(header_title))
                .when_some(hover_hint, |el, pill| el.child(pill)),
        )
        .child(ctrl_slot)
}
