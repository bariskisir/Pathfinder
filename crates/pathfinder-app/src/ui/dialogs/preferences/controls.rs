use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn pref_pill(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_tap: crate::ui::widgets::AppActionFn,
) -> gpui_kit::AnyElement {
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);

    div()
        .id(id.into())
        .px(px(9.0))
        .py(px(4.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_xs()
        .bg(if active { accent } else { sidebar_bg })
        .border_1()
        .border_color(if active { accent } else { border })
        .text_color(if active { accent_fg } else { fg })
        .on_click(cx.listener(move |this, _, w, cx| on_tap(this, w, cx)))
        .child(label.into())
        .into_any_element()
}

pub(super) fn pref_chk_row(
    id: &'static str,
    label: String,
    on: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_tap: crate::ui::widgets::AppActionFn,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .py(px(2.0))
        .cursor_pointer()
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, w, cx| on_tap(this, w, cx)))
        .child(format!("{} {label}", if on { "☑" } else { "☐" }))
}
