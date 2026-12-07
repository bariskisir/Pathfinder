use super::popup_scroll::{compute_end_idx, compute_max_offset, render_scroll_btn};
use super::{
    CTX_CHROME_PADDING, CTX_HEADER_HEIGHT, CTX_ITEM_HEIGHT, CTX_SCROLL_BTN_HEIGHT, CtxEntry,
};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollEvent,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

pub(super) fn render_popup_list(
    app: &mut PathFinderApp,
    mut entries: Vec<CtxEntry>,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let bg = color_to_hsla(p.menu_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.accent_blue);
    let sel_fg = color_to_hsla(p.accent_blue_fg);
    let err_fg = color_to_hsla(p.error_fg);

    let vp_h = f32::from(window.viewport_size().height);
    let max_h = (vp_h - 64.0).clamp(150.0, 560.0);
    let total_h: f32 = entries.iter().map(CtxEntry::height).sum::<f32>() + CTX_CHROME_PADDING;
    let overflows = total_h > max_h;

    let (start_idx, end_idx, max_offset) = if overflows {
        let body_budget = (max_h - CTX_CHROME_PADDING - CTX_SCROLL_BTN_HEIGHT * 2.0).max(72.0);
        let max_off = compute_max_offset(&entries, body_budget);
        let start = app.context_menu_scroll_offset.min(max_off);
        let end = compute_end_idx(&entries, start, body_budget);
        (start, end, max_off)
    } else {
        (0, entries.len(), 0)
    };

    let can_up = overflows && start_idx > 0;
    let can_down = overflows && end_idx < entries.len();

    let mut vis_start = start_idx;
    let mut vis_end = end_idx;
    while vis_start < vis_end && entries[vis_start].is_separator() {
        vis_start += 1;
    }
    while vis_end > vis_start && entries[vis_end - 1].is_separator() {
        vis_end -= 1;
    }

    let mut list = div()
        .id("context-menu-popup")
        .min_w(px(265.0))
        .max_w(px(340.0))
        .p(px(4.0))
        .rounded(px(5.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .flex()
        .flex_col()
        .occlude()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.close_context_menu(cx);
        }))
        .on_scroll(cx.listener(move |this, evt: &ScrollEvent, _, cx| {
            cx.stop_propagation();
            if !overflows {
                return;
            }
            let dy = f32::from(evt.delta.pixel_delta(px(20.0)).y);
            if dy < -0.5 {
                this.context_menu_scroll_offset =
                    (this.context_menu_scroll_offset + 2).min(max_offset);
                cx.notify();
            } else if dy > 0.5 {
                this.context_menu_scroll_offset = this.context_menu_scroll_offset.saturating_sub(2);
                cx.notify();
            }
        }));

    if overflows {
        list = list.child(render_scroll_btn(true, can_up, max_offset, &p, cx));
    }

    for entry in entries.drain(vis_start..vis_end) {
        match entry {
            CtxEntry::Header(title) => {
                list = list.child(
                    div()
                        .h(px(CTX_HEADER_HEIGHT))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child(title),
                );
            }
            CtxEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            CtxEntry::Item {
                id,
                label,
                shortcut,
                enabled,
                danger,
                action,
            } => {
                let text_col = if !enabled {
                    muted.opacity(0.55)
                } else if danger {
                    err_fg
                } else {
                    fg
                };
                let sc_col = if !enabled { muted.opacity(0.45) } else { muted };
                let dbg_id = id.clone();
                let mut row = div()
                    .id(SharedString::from(format!("ctx-{id}")))
                    .debug_selector(move || format!("ctx-{dbg_id}"))
                    .w_full()
                    .h(px(CTX_ITEM_HEIGHT))
                    .px(px(10.0))
                    .rounded(px(3.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .text_xs()
                    .text_color(text_col)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

                if enabled {
                    row = row
                        .cursor_pointer()
                        .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.close_context_menu(cx);
                            action(this, window, cx);
                        }));
                }

                list = list.child(
                    row.child(div().overflow_hidden().whitespace_nowrap().child(label))
                        .when(!shortcut.is_empty(), |el| {
                            el.child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(sc_col)
                                    .whitespace_nowrap()
                                    .child(shortcut),
                            )
                        }),
                );
            }
        }
    }

    if overflows {
        list = list.child(render_scroll_btn(false, can_down, max_offset, &p, cx));
    }

    list
}
