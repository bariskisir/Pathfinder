use super::ref_check::render_ref_checkbox;
use crate::state::{BRANCH_ROW_HEIGHT, ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_remote_branch_row(
    idx: usize,
    name: &str,
    is_sel: bool,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let checkbox = check.map(|c| render_ref_checkbox(format!("lchk-remote-{idx}"), name, c, p, cx));
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let rname = name.to_string();
    let rctx = name.to_string();
    div()
        .id(SharedString::from(format!("rbr-{idx}")))
        .debug_selector(move || format!("rbr-{idx}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(10.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .cursor_pointer()
        .bg(if is_sel {
            sel_bg
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(if is_sel { sel_fg } else { muted })
        .hover(move |s| {
            if is_sel {
                s.bg(sel_bg)
            } else {
                s.bg(hover).text_color(fg)
            }
        })
        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.selected_branch = Some(rname.clone());
                tab.selected_tag = None;
            }
            if evt.click_count() >= 2 {
                this.checkout_remote_branch(&rname, cx);
            } else {
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                this.focus_pane(FocusedPane::Branches, w, cx);
                if let Some(tab) = this.active_tab_mut() {
                    tab.selected_branch = Some(rctx.clone());
                    tab.selected_tag = None;
                }
                this.open_context_menu(
                    ContextMenuTarget::RemoteBranch { name: rctx.clone() },
                    evt.position,
                    cx,
                );
            }),
        )
        .children(checkbox)
        .child("☁")
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(name.to_string()),
        )
}

pub(super) fn render_tag_row(
    idx: usize,
    name: &str,
    is_sel: bool,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let checkbox = check.map(|c| render_ref_checkbox(format!("lchk-tag-{idx}"), name, c, p, cx));
    let fg = color_to_hsla(p.sidebar_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let tco = name.to_string();
    let tctx = name.to_string();
    div()
        .id(SharedString::from(format!("tag-{idx}")))
        .debug_selector(move || format!("tag-{idx}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(10.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .cursor_pointer()
        .bg(if is_sel {
            sel_bg
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(if is_sel { sel_fg } else { fg })
        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.selected_tag = Some(tco.clone());
                tab.selected_branch = None;
            }
            if evt.click_count() >= 2 {
                this.checkout_ref(&tco, cx);
            } else {
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                this.focus_pane(FocusedPane::Branches, w, cx);
                if let Some(tab) = this.active_tab_mut() {
                    tab.selected_tag = Some(tctx.clone());
                    tab.selected_branch = None;
                }
                this.open_context_menu(
                    ContextMenuTarget::Tag { name: tctx.clone() },
                    evt.position,
                    cx,
                );
            }),
        )
        .children(checkbox)
        .child("🏷")
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(name.to_string()),
        )
}
