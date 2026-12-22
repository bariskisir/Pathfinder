use super::popup_scroll::{compute_end_idx, compute_max_offset, render_scroll_btn};
use super::{
    CTX_CHROME_PADDING, CTX_HEADER_HEIGHT, CTX_ITEM_HEIGHT, CTX_SCROLL_BTN_HEIGHT, CtxEntry,
};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    ScrollEvent, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

#[allow(clippy::too_many_arguments)]
fn render_ctx_item_row(
    id: String,
    label: String,
    shortcut: String,
    enabled: bool,
    danger: bool,
    indent: bool,
    action: crate::ui::widgets::AppActionFn,
    clear_submenu_on_hover: bool,
    fg: Hsla,
    muted: Hsla,
    sel_bg: Hsla,
    sel_fg: Hsla,
    err_fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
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
        .pl(px(if indent { 22.0 } else { 10.0 }))
        .pr(px(10.0))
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
    if clear_submenu_on_hover {
        row = row.on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if *hovered && this.context_menu_submenu.is_some() {
                this.context_menu_submenu = None;
                cx.notify();
            }
        }));
    }

    row.child(div().overflow_hidden().whitespace_nowrap().child(label))
        .when(!shortcut.is_empty(), |el| {
            el.child(
                div()
                    .flex_shrink_0()
                    .text_color(sc_col)
                    .whitespace_nowrap()
                    .child(shortcut),
            )
        })
        .into_any_element()
}

pub(super) fn render_popup_list(
    app: &mut PathFinderApp,
    mut entries: Vec<CtxEntry>,
    anchor_x: f32,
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
    let max_h = (vp_h - 16.0).max(150.0);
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

    let open_sub = app.context_menu_submenu.clone();
    let mut active_sub_flyout: Option<(String, Vec<CtxEntry>, f32)> = None;
    let mut y_cursor = 4.0_f32
        + if overflows {
            CTX_SCROLL_BTN_HEIGHT
        } else {
            0.0
        };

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
        let entry_h = entry.height();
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
            CtxEntry::GroupLabel(title) => {
                list = list.child(
                    div()
                        .h(px(CTX_ITEM_HEIGHT))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .text_xs()
                        .text_color(fg)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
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
                indent,
                action,
            } => {
                list = list.child(render_ctx_item_row(
                    id, label, shortcut, enabled, danger, indent, action, true, fg, muted, sel_bg,
                    sel_fg, err_fg, cx,
                ));
            }
            CtxEntry::Submenu { id, label, items } => {
                let is_open = open_sub.as_deref() == Some(id.as_str());
                let dbg_id = id.clone();
                let hover_id = id.clone();
                let click_id = id.clone();
                if is_open {
                    active_sub_flyout = Some((id.clone(), items, y_cursor));
                }
                list = list.child(
                    div()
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
                        .cursor_pointer()
                        .text_xs()
                        .bg(if is_open {
                            sel_bg
                        } else {
                            gpui_kit::transparent_black()
                        })
                        .text_color(if is_open { sel_fg } else { fg })
                        .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered
                                && this.context_menu_submenu.as_deref() != Some(hover_id.as_str())
                            {
                                this.context_menu_submenu = Some(hover_id.clone());
                                cx.notify();
                            }
                        }))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.context_menu_submenu = Some(click_id.clone());
                            cx.notify();
                        }))
                        .child(div().overflow_hidden().whitespace_nowrap().child(label))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(if is_open { sel_fg } else { muted })
                                .child("›"),
                        ),
                );
            }
        }
        y_cursor += entry_h;
    }

    if overflows {
        list = list.child(render_scroll_btn(false, can_down, max_offset, &p, cx));
    }

    let list_h = y_cursor
        + if overflows {
            CTX_SCROLL_BTN_HEIGHT
        } else {
            0.0
        }
        + 6.0;

    let mut wrap = div()
        .id("context-menu-wrap")
        .relative()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.close_context_menu(cx);
        }))
        .child(list);

    if let Some((sub_id, sub_items, top_y)) = active_sub_flyout {
        let sub_h: f32 = sub_items.iter().map(CtxEntry::height).sum::<f32>() + CTX_CHROME_PADDING;
        let clamped_top = (top_y - 4.0).min((list_h - sub_h).max(0.0)).max(0.0);
        let vp_w = f32::from(window.viewport_size().width);
        let open_left = anchor_x + 280.0 + 240.0 > vp_w - 8.0;

        let dbg_sub = sub_id.clone();
        let mut sub = div()
            .id(SharedString::from(format!("ctx-sub-{sub_id}")))
            .debug_selector(move || format!("ctx-sub-{dbg_sub}"))
            .absolute()
            .top(px(clamped_top));
        sub = if open_left {
            sub.right(relative(1.0)).mr(px(-2.0))
        } else {
            sub.left(relative(1.0)).ml(px(-2.0))
        };
        let mut sub = sub
            .min_w(px(210.0))
            .max_w(px(300.0))
            .p(px(4.0))
            .rounded(px(5.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .shadow_lg()
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        for entry in sub_items {
            match entry {
                CtxEntry::Separator => {
                    sub = sub.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
                }
                CtxEntry::Item {
                    id,
                    label,
                    shortcut,
                    enabled,
                    danger,
                    indent,
                    action,
                } => {
                    sub = sub.child(render_ctx_item_row(
                        id, label, shortcut, enabled, danger, indent, action, false, fg, muted,
                        sel_bg, sel_fg, err_fg, cx,
                    ));
                }
                CtxEntry::Header(_) | CtxEntry::GroupLabel(_) | CtxEntry::Submenu { .. } => {}
            }
        }
        wrap = wrap.child(sub);
    }

    wrap
}
