use super::{MENU_ITEM_HEIGHT, MenuEntry};
use crate::state::PathFinderApp;
use crate::ui::widgets::AppActionFn;
use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_menu_item_row(
    id: String,
    label: String,
    shortcut: String,
    enabled: bool,
    action: AppActionFn,
    clear_submenu_on_hover: bool,
    fg: Hsla,
    muted: Hsla,
    sel_bg: Hsla,
    sel_fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let dbg_id = id.clone();
    let disabled_fg = muted.opacity(0.55);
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
        .gap(px(12.0))
        .text_xs()
        .text_color(if enabled { fg } else { disabled_fg })
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.set_open_menu(None, cx);
                    action(this, window, cx);
                }))
        })
        .when(clear_submenu_on_hover, |el| {
            el.on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered && this.open_submenu.is_some() {
                    this.open_submenu = None;
                    cx.notify();
                }
            }))
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(label)
        .when(!shortcut.is_empty(), |el| {
            el.child(
                div()
                    .text_color(if enabled { muted } else { disabled_fg })
                    .child(shortcut),
            )
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_submenu_trigger(
    id: String,
    label: String,
    is_open: bool,
    fg: Hsla,
    muted: Hsla,
    sel_bg: Hsla,
    sel_fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let trig_dbg = id.clone();
    let hover_id = id.clone();
    let click_id = id.clone();

    div()
        .id(SharedString::from(format!("mi-{id}")))
        .debug_selector(move || format!("mi-{trig_dbg}"))
        .w_full()
        .h(px(MENU_ITEM_HEIGHT))
        .px(px(10.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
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
            if *hovered && this.open_submenu.as_deref() != Some(hover_id.as_str()) {
                this.open_submenu = Some(hover_id.clone());
                cx.notify();
            }
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.open_submenu = Some(click_id.clone());
            cx.notify();
        }))
        .child(label)
        .child(
            div()
                .text_color(if is_open { sel_fg } else { muted })
                .child("▸"),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_submenu_flyout(
    id: String,
    children: Vec<MenuEntry>,
    top_offset: f32,
    bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    border: Hsla,
    sel_bg: Hsla,
    sel_fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let dbg_id = id.clone();
    let mut sub_list = div()
        .id(SharedString::from(format!("menu-sub-{id}")))
        .debug_selector(move || format!("menu-sub-{dbg_id}"))
        .mt(px(top_offset.max(0.0)))
        .ml(px(-2.0))
        .w(px(250.0))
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
        });

    for entry in children {
        match entry {
            MenuEntry::Separator => {
                sub_list = sub_list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            MenuEntry::Item {
                id: cid,
                label: clabel,
                shortcut,
                enabled,
                action,
            } => {
                sub_list = sub_list.child(render_menu_item_row(
                    cid, clabel, shortcut, enabled, action, false, fg, muted, sel_bg, sel_fg, cx,
                ));
            }
            MenuEntry::Submenu { .. } => {}
        }
    }

    sub_list.into_any_element()
}
