use super::{CTX_SCROLL_BTN_HEIGHT, CTX_SCROLL_STEP, CtxEntry};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn compute_max_offset(entries: &[CtxEntry], body_budget: f32) -> usize {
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

pub(super) fn compute_end_idx(entries: &[CtxEntry], start: usize, body_budget: f32) -> usize {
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

pub(super) fn render_scroll_btn(
    is_up: bool,
    enabled: bool,
    max_offset: usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover_bg = color_to_hsla(p.list_hover_bg);

    let id = if is_up {
        "ctx-scroll-up"
    } else {
        "ctx-scroll-down"
    };
    let label = if enabled {
        if is_up { "▲" } else { "▼" }
    } else {
        "·"
    };

    div()
        .id(id)
        .w_full()
        .h(px(CTX_SCROLL_BTN_HEIGHT))
        .rounded(px(3.0))
        .when(is_up, gpui_kit::Styled::border_b_1)
        .when(!is_up, gpui_kit::Styled::border_t_1)
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(if enabled { fg } else { muted })
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    if is_up {
                        this.context_menu_scroll_offset = this
                            .context_menu_scroll_offset
                            .saturating_sub(CTX_SCROLL_STEP);
                    } else {
                        this.context_menu_scroll_offset =
                            (this.context_menu_scroll_offset + CTX_SCROLL_STEP).min(max_offset);
                    }
                    cx.notify();
                }))
        })
        .child(label)
}
