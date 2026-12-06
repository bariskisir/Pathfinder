use super::ref_check::render_ref_checkbox;
use crate::state::{BRANCH_ROW_HEIGHT, ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_local_branch_row(
    idx: usize,
    name: &str,
    is_cur: bool,
    ahead: usize,
    behind: usize,
    is_sel: bool,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let checkbox = check.map(|c| render_ref_checkbox(format!("lchk-local-{idx}"), name, c, p, cx));
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let bname_click = name.to_string();
    let bname_ctx = name.to_string();
    let track = if ahead > 0 || behind > 0 {
        format!("↑{ahead} ↓{behind}")
    } else {
        String::new()
    };

    let mut row = div()
        .id(SharedString::from(format!("lbr-{idx}")))
        .debug_selector(move || format!("lbr-{idx}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(10.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .text_xs()
        .cursor_pointer()
        .bg(if is_sel {
            sel_bg
        } else {
            gpui_kit::transparent_black()
        })
        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.selected_branch = Some(bname_click.clone());
                tab.selected_tag = None;
            }
            if evt.click_count() >= 2 && !is_cur {
                this.checkout_ref(&bname_click, cx);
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
                    tab.selected_branch = Some(bname_ctx.clone());
                    tab.selected_tag = None;
                }
                this.open_context_menu(
                    ContextMenuTarget::LocalBranch {
                        name: bname_ctx.clone(),
                        is_current: is_cur,
                    },
                    evt.position,
                    cx,
                );
            }),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .gap(px(5.0))
                .overflow_hidden()
                .text_color(if is_sel {
                    sel_fg
                } else if is_cur {
                    accent
                } else {
                    fg
                })
                .font_weight(if is_cur {
                    gpui_kit::FontWeight::SEMIBOLD
                } else {
                    gpui_kit::FontWeight::NORMAL
                })
                .children(checkbox)
                .child(if is_cur { "●" } else { "○" })
                .child(
                    div()
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(name.to_string()),
                ),
        );

    if !track.is_empty() {
        row = row.child(
            div()
                .flex_shrink_0()
                .text_color(if is_sel { sel_fg } else { muted })
                .child(track),
        );
    }
    row
}
