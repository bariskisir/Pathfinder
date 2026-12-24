use crate::foundation::PathFinderPalette;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled, div, px, rems,
};

pub(super) fn render_ref_checkbox(
    id: String,
    ref_name: &str,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let name = ref_name.to_string();
    render_history_checkbox(id, checked, p, cx, move |app, cx| app.toggle_log_checked_ref(&name, cx))
}

pub(crate) fn render_history_checkbox(
    id: String,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    toggle: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.input_border);
    let dbg = id.clone();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || dbg)
        .w(rems(0.8125))
        .h(rems(0.8125))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(2.0))
        .border_1()
        .border_color(if checked { accent } else { border })
        .bg(if checked { accent } else { gpui_kit::transparent_black() })
        .text_color(color_to_hsla(p.accent_blue_fg))
        .text_size(rems(0.625))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                toggle(this, cx);
            }),
        )
        .child(if checked { "✓" } else { "" })
        .into_any_element()
}
