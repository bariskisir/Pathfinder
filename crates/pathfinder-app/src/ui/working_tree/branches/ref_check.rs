use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled,
    div, px, rems,
};
use pathfinder_core::PathFinderPalette;

/// Compact checkbox shown on branch / tag rows in the Log Graph perspective.
/// Checked refs become the exact set of refs the commit graph is built from.
pub(super) fn render_ref_checkbox(
    id: String,
    ref_name: &str,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.input_border);
    let name = ref_name.to_string();
    let dbg = id.clone();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || dbg.clone())
        .w(rems(0.8125))
        .h(rems(0.8125))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(2.0))
        .border_1()
        .border_color(if checked { accent } else { border })
        .bg(if checked {
            accent
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(color_to_hsla(p.accent_blue_fg))
        .text_size(rems(0.625))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_log_checked_ref(&name, cx);
            }),
        )
        .child(if checked { "✓" } else { "" })
}
