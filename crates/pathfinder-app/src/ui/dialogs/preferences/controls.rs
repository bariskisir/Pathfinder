use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

/// Section header with crisp bold label and trailing horizontal divider rule (Screenshots 132–166).
pub(super) fn pref_section_heading(
    title: String,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.tab_active_fg);
    let border = color_to_hsla(p.border);
    div()
        .w_full()
        .pt(px(4.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .whitespace_nowrap()
                .child(title),
        )
        .child(div().flex_1().h(px(1.0)).bg(border))
}

pub(super) fn pref_pill(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_tap: crate::ui::widgets::AppActionFn,
) -> AnyElement {
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);

    let id_shared: SharedString = id.into();
    let dbg_id = id_shared.to_string();
    div()
        .id(id_shared)
        .debug_selector(move || dbg_id)
        .px(px(9.0))
        .py(px(4.0))
        .rounded(px(f32::from(p.control_radius_px)))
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
        .w_full()
        .min_w(px(0.0))
        .py(px(2.0))
        .cursor_pointer()
        .flex()
        .items_start()
        .gap(px(6.0))
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, w, cx| on_tap(this, w, cx)))
        .child(div().flex_shrink_0().child(if on { "☑" } else { "☐" }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .whitespace_normal()
                .child(label),
        )
}

pub(super) fn pref_radio_row(
    id: &'static str,
    label: String,
    selected: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_tap: crate::ui::widgets::AppActionFn,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.input_border);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .w_full()
        .min_w(px(0.0))
        .py(px(2.0))
        .cursor_pointer()
        .flex()
        .items_start()
        .gap(px(6.0))
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, w, cx| on_tap(this, w, cx)))
        .child(
            div()
                .mt(px(2.0))
                .w(px(12.0))
                .h(px(12.0))
                .flex_shrink_0()
                .rounded(px(6.0))
                .border_1()
                .border_color(if selected { accent } else { border })
                .flex()
                .items_center()
                .justify_center()
                .child(if selected {
                    div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(accent)
                } else {
                    div()
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .whitespace_normal()
                .child(label),
        )
}
