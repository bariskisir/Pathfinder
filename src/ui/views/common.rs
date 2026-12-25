use crate::foundation::PathFinderPalette;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    px,
};

pub(crate) fn truncate_header_path(path: &str, max_chars: usize) -> String {
    let total = path.chars().count();
    if total <= max_chars || max_chars < 6 {
        return path.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let tail: String = path.chars().rev().take(keep).collect::<Vec<_>>().into_iter().rev().collect();
    format!("…{tail}")
}

pub(crate) fn special_header(
    title: impl Into<SharedString>,
    p: &PathFinderPalette,
    actions: gpui_kit::AnyElement,
) -> impl IntoElement {
    div()
        .h(px(34.0))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(color_to_hsla(p.tab_active_fg))
                .child(title.into()),
        )
        .child(div().flex_shrink_0().child(actions))
}

pub(crate) fn pill_btn(
    id: SharedString,
    label: impl Into<SharedString>,
    bg: gpui_kit::Hsla,
    fg: gpui_kit::Hsla,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let dbg_id = id.to_string();
    div()
        .id(id)
        .debug_selector(move || dbg_id)
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .whitespace_nowrap()
        .cursor_pointer()
        .on_click(on_click)
        .child(label.into())
}

pub(crate) fn toggle_pill_btn(
    id: SharedString,
    label: impl Into<SharedString>,
    active: bool,
    p: &PathFinderPalette,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let bg = if active { color_to_hsla(p.accent_blue) } else { color_to_hsla(p.widget_bg) };
    let fg = if active { color_to_hsla(p.accent_blue_fg) } else { color_to_hsla(p.muted_fg) };
    pill_btn(id, label, bg, fg, on_click)
}

pub(crate) fn render_loading_panel(
    id: &'static str,
    message: String,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.0))
        .child(
            div()
                .px(px(14.0))
                .py(px(8.0))
                .rounded(px(6.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(div().w(px(7.0)).h(px(7.0)).rounded(px(4.0)).bg(accent))
                .child(message),
        )
        .into_any_element()
}

pub(crate) fn render_loading_overlay(
    id: &'static str,
    message: String,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg).opacity(0.72);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .absolute()
        .inset_0()
        .size_full()
        .bg(bg)
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(5.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .shadow_md()
                .flex()
                .items_center()
                .gap(px(7.0))
                .text_xs()
                .text_color(fg)
                .child(div().w(px(7.0)).h(px(7.0)).rounded(px(4.0)).bg(accent))
                .child(message),
        )
        .into_any_element()
}
