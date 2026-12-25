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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HistoryCheckState {
    Unchecked,
    Partial,
    Checked,
}

pub(crate) fn render_history_checkbox(
    id: String,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    toggle: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let state = if checked { HistoryCheckState::Checked } else { HistoryCheckState::Unchecked };
    render_history_checkbox_state(id, state, p, cx, toggle)
}

pub(crate) fn render_history_checkbox_state(
    id: String,
    state: HistoryCheckState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    toggle: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let debug_id = id.clone();
    render_history_checkbox_with_debug(id, debug_id, state, p, cx, toggle)
}

pub(crate) fn render_history_checkbox_with_debug(
    id: String,
    debug_id: String,
    state: HistoryCheckState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    toggle: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let accent = color_to_hsla(p.accent_blue);
    let (border_col, bg_col, fg_col, glyph) = match state {
        HistoryCheckState::Checked => (accent, accent, color_to_hsla(p.accent_blue_fg), "✓"),
        HistoryCheckState::Partial => (accent, gpui_kit::transparent_black(), accent, "−"),
        HistoryCheckState::Unchecked => (
            color_to_hsla(p.muted_fg).opacity(0.75),
            color_to_hsla(p.editor_bg).opacity(0.45),
            color_to_hsla(p.accent_blue_fg),
            "",
        ),
    };
    div()
        .id(SharedString::from(id))
        .debug_selector(move || debug_id)
        .w(rems(0.8125))
        .h(rems(0.8125))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(2.0))
        .border_1()
        .border_color(border_col)
        .bg(bg_col)
        .text_color(fg_col)
        .text_size(rems(0.625))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                toggle(this, cx);
            }),
        )
        .child(glyph)
        .into_any_element()
}
