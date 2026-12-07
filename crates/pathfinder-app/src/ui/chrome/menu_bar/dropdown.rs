use super::dropdown_scroll::{
    compute_end_index, compute_max_start_offset, render_scroll_down_btn, render_scroll_up_btn,
};
use super::entries::build_menu_entries;
use super::submenu::{render_menu_item_row, render_submenu_flyout, render_submenu_trigger};
use super::{MENU_CHROME_PADDING, MENU_SCROLL_BTN_HEIGHT, MenuEntry};
use crate::state::{PathFinderApp, TopMenu};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Anchor, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    ScrollEvent, SharedString, Styled, anchored, deferred, div, prelude::FluentBuilder as _, px,
};

/// Anchored dropdown panel directly below its owning top menu button, with
/// cascading flyout submenus, viewport clamping, and ▲ / ▼ overflow scroll controls.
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
    let max_dd_h = (viewport_h - 30.0 - 56.0).max(150.0);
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
    let (mut vis_start, mut vis_end) = (start_idx, end_idx);
    while vis_start < vis_end && entries[vis_start].is_separator() {
        vis_start += 1;
    }
    while vis_end > vis_start && entries[vis_end - 1].is_separator() {
        vis_end -= 1;
    }

    let mut list = div()
        .id(SharedString::from(format!("menu-dropdown-{menu:?}")))
        .debug_selector(move || format!("menu-dd-{menu:?}"))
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
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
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

    let mut cur_y = 4.0f32;
    if overflows {
        list = list.child(render_scroll_up_btn(
            can_scroll_up,
            fg,
            muted,
            border,
            hover_bg,
            cx,
        ));
        cur_y += MENU_SCROLL_BTN_HEIGHT;
    }

    let open_submenu = app.open_submenu.clone();
    let mut active_flyout = None;
    for entry in entries.drain(vis_start..vis_end) {
        let h = entry.height();
        match entry {
            MenuEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            MenuEntry::Submenu {
                id,
                label,
                children,
            } => {
                let is_open = open_submenu.as_deref() == Some(id.as_str());
                list = list.child(render_submenu_trigger(
                    id.clone(),
                    label,
                    is_open,
                    fg,
                    muted,
                    sel_bg,
                    sel_fg,
                    cx,
                ));
                if is_open {
                    active_flyout = Some(render_submenu_flyout(
                        id,
                        children,
                        (cur_y - 4.0).max(0.0),
                        bg,
                        fg,
                        muted,
                        border,
                        sel_bg,
                        sel_fg,
                        cx,
                    ));
                }
            }
            MenuEntry::Item {
                id,
                label,
                shortcut,
                enabled,
                action,
            } => {
                list = list.child(render_menu_item_row(
                    id, label, shortcut, enabled, action, true, fg, muted, sel_bg, sel_fg, cx,
                ));
            }
        }
        cur_y += h;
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

    let container = div()
        .mt(px(2.0))
        .flex()
        .items_start()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.set_open_menu(None, cx);
            }),
        )
        .on_mouse_down_out(cx.listener(|this, evt: &MouseDownEvent, _, cx| {
            if evt.position.y > px(28.0) {
                this.set_open_menu(None, cx);
            }
        }))
        .child(list)
        .when_some(active_flyout, gpui_kit::ParentElement::child);

    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(8.0))
            .child(container),
    )
    .with_priority(10)
}
