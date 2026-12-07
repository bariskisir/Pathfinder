use super::ref_check::render_ref_checkbox;
use crate::state::{BRANCH_ROW_HEIGHT, ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_local_branch_row(
    idx: usize,
    name: &str,
    display_name: &str,
    depth: usize,
    is_cur: bool,
    upstream: Option<&str>,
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
    let added = color_to_hsla(p.git_added);
    let warn = color_to_hsla(p.warning_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let bname_click = name.to_string();
    let bname_ctx = name.to_string();

    // Compact upstream label: e.g. `origin/master` -> `> origin` when branch names match, else `> upstream`
    let upstream_hint = upstream.map(|up| {
        if let Some((remote, rbranch)) = up.split_once('/')
            && rbranch == name
        {
            format!("> {remote}")
        } else {
            format!("> {up}")
        }
    });

    let mut row = div()
        .id(SharedString::from(format!("lbr-{idx}")))
        .debug_selector(move || format!("lbr-{idx}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(18.0 + depth as f32 * 14.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(5.0))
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
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .overflow_hidden()
                .children(checkbox)
                .child(if is_cur {
                    Icon::new(IconName::Play)
                        .size(px(10.0))
                        .text_color(if is_sel { sel_fg } else { added })
                } else {
                    Icon::new(IconName::GitBranch)
                        .size(px(11.0))
                        .text_color(if is_sel { sel_fg } else { muted })
                })
                .child(
                    div()
                        .font_weight(if is_cur {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_sel { sel_fg } else { fg })
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(display_name.to_string()),
                )
                .when_some(upstream_hint, |el, hint| {
                    el.child(
                        div()
                            .text_color(if is_sel { sel_fg } else { muted })
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(hint),
                    )
                }),
        );

    if ahead > 0 || behind > 0 {
        let mut pills = div().flex().items_center().gap(px(3.0)).flex_shrink_0();
        if ahead > 0 {
            let mut pill_bg = accent;
            pill_bg.a = 0.22;
            pills = pills.child(
                div()
                    .px(px(4.0))
                    .py(px(0.5))
                    .rounded(px(3.0))
                    .bg(if is_sel { sel_fg.opacity(0.2) } else { pill_bg })
                    .text_size(rems(0.625))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_sel { sel_fg } else { accent })
                    .child(format!("+{ahead}")),
            );
        }
        if behind > 0 {
            let mut pill_bg = warn;
            pill_bg.a = 0.22;
            pills = pills.child(
                div()
                    .px(px(4.0))
                    .py(px(0.5))
                    .rounded(px(3.0))
                    .bg(if is_sel { sel_fg.opacity(0.2) } else { pill_bg })
                    .text_size(rems(0.625))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_sel { sel_fg } else { warn })
                    .child(format!("-{behind}")),
            );
        }
        row = row.child(pills);
    }
    row
}
