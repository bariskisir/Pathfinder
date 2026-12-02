use super::{MENU_SCROLL_BTN_HEIGHT, MENU_SCROLL_STEP, MenuEntry};
use crate::state::PathFinderApp;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

pub(super) fn compute_max_start_offset(entries: &[MenuEntry], body_budget: f32) -> usize {
    let mut used = 0.0_f32;
    let mut idx = entries.len();
    while idx > 0 {
        let h = entries[idx - 1].height();
        if used + h > body_budget && idx < entries.len() {
            break;
        }
        used += h;
        idx -= 1;
    }
    idx
}

pub(super) fn compute_end_index(entries: &[MenuEntry], start: usize, body_budget: f32) -> usize {
    let mut used = 0.0_f32;
    let mut end = start;
    while end < entries.len() {
        let h = entries[end].height();
        if used + h > body_budget && end > start {
            break;
        }
        used += h;
        end += 1;
    }
    end
}

pub(super) fn render_scroll_up_btn(
    can_scroll_up: bool,
    fg: Hsla,
    muted: Hsla,
    border: Hsla,
    hover_bg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    div()
        .id("menu-scroll-up")
        .debug_selector(|| "menu-scroll-up".to_string())
        .w_full()
        .h(px(MENU_SCROLL_BTN_HEIGHT))
        .rounded(px(3.0))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(if can_scroll_up { fg } else { muted })
        .when(can_scroll_up, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.menu_scroll_offset =
                        this.menu_scroll_offset.saturating_sub(MENU_SCROLL_STEP);
                    cx.notify();
                }))
        })
        .child(if can_scroll_up { "▲" } else { "·" })
}

pub(super) fn render_scroll_down_btn(
    can_scroll_down: bool,
    max_offset: usize,
    fg: Hsla,
    muted: Hsla,
    border: Hsla,
    hover_bg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    div()
        .id("menu-scroll-down")
        .debug_selector(|| "menu-scroll-down".to_string())
        .w_full()
        .h(px(MENU_SCROLL_BTN_HEIGHT))
        .rounded(px(3.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(if can_scroll_down { fg } else { muted })
        .when(can_scroll_down, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.menu_scroll_offset =
                        (this.menu_scroll_offset + MENU_SCROLL_STEP).min(max_offset);
                    cx.notify();
                }))
        })
        .child(if can_scroll_down { "▼" } else { "·" })
}
