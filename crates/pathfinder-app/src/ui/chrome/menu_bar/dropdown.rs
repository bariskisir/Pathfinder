use super::dropdown_scroll::{
    compute_end_index, compute_max_start_offset, render_scroll_down_btn, render_scroll_up_btn,
};
use super::entries::build_menu_entries;
use super::{MENU_CHROME_PADDING, MENU_ITEM_HEIGHT, MENU_SCROLL_BTN_HEIGHT, MenuEntry};
use crate::state::{PathFinderApp, TopMenu};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Anchor, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    ScrollEvent, SharedString, StatefulInteractiveElement, Styled, anchored, deferred, div,
    prelude::FluentBuilder as _, px,
};

/// Anchored dropdown panel directly below its owning top menu button, with
/// automatic viewport bottom-margin clamping and ▲ / ▼ overflow scroll controls.
pub(super) fn render_menu_dropdown(
    app: &mut PathFinderApp,
    menu: TopMenu,
    viewport_h: f32,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let bg = color_to_hsla(p.menu_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.accent_blue);
    let sel_fg = color_to_hsla(p.accent_blue_fg);
    let hover_bg = color_to_hsla(p.list_hover_bg);

    let mut entries = build_menu_entries(app, menu);

    // Leave 28px top bar + 56px bottom viewport padding so menus never cover the full screen.
    let max_dd_h = (viewport_h - 30.0 - 56.0).clamp(150.0, 520.0);
    let total_h: f32 = entries.iter().map(MenuEntry::height).sum::<f32>() + MENU_CHROME_PADDING;
    let overflows = total_h > max_dd_h;

    let (start_idx, end_idx, max_offset) = if overflows {
        let body_budget = (max_dd_h - MENU_CHROME_PADDING - MENU_SCROLL_BTN_HEIGHT * 2.0).max(72.0);
        let max_off = compute_max_start_offset(&entries, body_budget);
        let start = app.menu_scroll_offset.min(max_off);
        let end = compute_end_index(&entries, start, body_budget);
        (start, end, max_off)
    } else {
        (0, entries.len(), 0)
    };

    let can_scroll_up = overflows && start_idx > 0;
    let can_scroll_down = overflows && end_idx < entries.len();

    // Trim any leading/trailing separator on the visible slice for crisp edges.
    let mut vis_start = start_idx;
    let mut vis_end = end_idx;
    while vis_start < vis_end && entries[vis_start].is_separator() {
        vis_start += 1;
    }
    while vis_end > vis_start && entries[vis_end - 1].is_separator() {
        vis_end -= 1;
    }

    let mut list = div()
        .id(SharedString::from(format!("menu-dropdown-{:?}", menu)))
        .debug_selector(move || format!("menu-dd-{:?}", menu))
        .w(px(296.0))
        .p(px(4.0))
        .rounded(px(5.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .flex()
        .flex_col()
        .occlude()
        .on_mouse_down_out(cx.listener(|this, evt: &MouseDownEvent, _, cx| {
            // Let the menu bar buttons themselves handle toggling/switching.
            if evt.position.y > px(28.0) {
                this.set_open_menu(None, cx);
            }
        }))
        .when(overflows, |el| {
            el.on_scroll(cx.listener(move |this, evt: &ScrollEvent, _, cx| {
                cx.stop_propagation();
                let dy = f32::from(evt.delta.pixel_delta(px(20.0)).y);
                if dy < -0.5 {
                    this.menu_scroll_offset = (this.menu_scroll_offset + 2).min(max_offset);
                    cx.notify();
                } else if dy > 0.5 {
                    this.menu_scroll_offset = this.menu_scroll_offset.saturating_sub(2);
                    cx.notify();
                }
            }))
        });

    if overflows {
        list = list.child(render_scroll_up_btn(
            can_scroll_up,
            fg,
            muted,
            border,
            hover_bg,
            cx,
        ));
    }

    for entry in entries.drain(vis_start..vis_end) {
        match entry {
            MenuEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            MenuEntry::Item {
                id,
                label,
                shortcut,
                action,
            } => {
                let dbg_id = id.clone();
                list = list.child(
                    div()
                        .id(SharedString::from(format!("mi-{id}")))
                        .debug_selector(move || format!("mi-{dbg_id}"))
                        .w_full()
                        .h(px(MENU_ITEM_HEIGHT))
                        .px(px(10.0))
                        .rounded(px(3.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(14.0))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(fg)
                        .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.set_open_menu(None, cx);
                            action(this, window, cx);
                        }))
                        .child(label)
                        .when(!shortcut.is_empty(), |el| {
                            el.child(div().text_color(muted).child(shortcut))
                        }),
                );
            }
        }
    }

    if overflows {
        list = list.child(render_scroll_down_btn(
            can_scroll_down,
            max_offset,
            fg,
            muted,
            border,
            hover_bg,
            cx,
        ));
    }

    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(8.0))
            .child(div().mt(px(2.0)).child(list)),
    )
    .with_priority(10)
}
