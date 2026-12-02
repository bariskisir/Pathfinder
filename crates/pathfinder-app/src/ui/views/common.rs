use crate::state::DIFF_LINE_HEIGHT;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use pathfinder_core::PathFinderPalette;

/// Visual column count of a line (counting tabs as 4 columns).
pub(crate) fn display_char_len(s: &str) -> usize {
    s.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// Computes dynamic row height for virtualized diff/conflict rows so wrapped lines
/// never clip or overlap adjacent rows.
pub(crate) fn wrapped_line_height(char_count: usize, cols_per_line: usize, word_wrap: bool) -> f32 {
    if !word_wrap {
        return DIFF_LINE_HEIGHT;
    }
    let cols = cols_per_line.max(16);
    if char_count <= cols {
        DIFF_LINE_HEIGHT
    } else {
        // Reserve ~18% slack because word wrapping breaks at whitespace boundaries
        // before reaching the exact right margin.
        let effective_cols = (cols * 82 / 100).max(16);
        let lines = char_count.div_ceil(effective_cols).clamp(1, 24);
        (lines as f32) * 18.0 + 4.0
    }
}

/// Shortens long relative paths from the left (`…/dir/file.rs`) so header controls never overflow.
pub(crate) fn truncate_header_path(path: &str, max_chars: usize) -> String {
    let total = path.chars().count();
    if total <= max_chars || max_chars < 6 {
        return path.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let tail: String = path
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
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
        .debug_selector(move || dbg_id.clone())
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
    let bg = if active {
        color_to_hsla(p.accent_blue)
    } else {
        color_to_hsla(p.widget_bg)
    };
    let fg = if active {
        color_to_hsla(p.accent_blue_fg)
    } else {
        color_to_hsla(p.muted_fg)
    };
    pill_btn(id, label, bg, fg, on_click)
}
