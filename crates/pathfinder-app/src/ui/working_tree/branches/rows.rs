use super::ref_check::render_ref_checkbox;
use crate::state::{
    BRANCH_ROW_HEIGHT, BranchSectionKind, ContextMenuTarget, FocusedPane, PathFinderApp,
};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_head_row(
    short_hash: &str,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let checkbox = check.map(|c| render_ref_checkbox("lchk-head".to_string(), "HEAD", c, p, cx));

    div()
        .id("br-head-row")
        .debug_selector(|| "br-head-row".to_string())
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .children(checkbox)
        .child(
            Icon::new(IconName::GitCommitHorizontal)
                .size(px(12.0))
                .text_color(accent),
        )
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child("HEAD"),
        )
        .child(
            div()
                .text_color(muted)
                .font_family("Consolas")
                .child(format!("({short_hash})")),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_section_header_row(
    idx: usize,
    kind: &BranchSectionKind,
    label: &str,
    subtitle: Option<&str>,
    count: usize,
    expanded: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);

    let (sec_id, icon_name, icon_color) = match kind {
        BranchSectionKind::Local => ("br-sec-local".to_string(), IconName::GitBranch, accent),
        BranchSectionKind::Remote(r) => (format!("br-sec-remote-{r}"), IconName::Cloud, muted),
        BranchSectionKind::Tags => (
            "br-sec-tags".to_string(),
            IconName::Tags,
            color_to_hsla(p.warning_fg),
        ),
    };
    let dbg_id = sec_id.clone();
    let kind_click = kind.clone();
    let kind_ctx = kind.clone();
    let url_ctx = subtitle.map(str::to_string);
    let title_str = format!("{label} ({count})");
    let sub_str = subtitle.map(|u| format!("— {u}"));

    div()
        .id(SharedString::from(format!("{sec_id}-{idx}")))
        .debug_selector(move || dbg_id)
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(4.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .text_xs()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.toggle_branch_section(&kind_click);
            }
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                this.focus_pane(FocusedPane::Branches, w, cx);
                this.open_context_menu(
                    ContextMenuTarget::BranchSection {
                        kind: kind_ctx.clone(),
                        url: url_ctx.clone(),
                    },
                    evt.position,
                    cx,
                );
            }),
        )
        .child(
            Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size(px(11.0))
            .text_color(muted),
        )
        .child(Icon::new(icon_name).size(px(12.0)).text_color(icon_color))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .whitespace_nowrap()
                .child(title_str),
        )
        .when_some(sub_str, |el, s| {
            el.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(muted)
                    .child(s),
            )
        })
}

pub(super) fn render_branch_folder_row(
    idx: usize,
    key: &str,
    label: &str,
    depth: usize,
    expanded: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let key_click = key.to_string();
    let dbg_key = key.replace([':', '/'], "-");

    div()
        .id(SharedString::from(format!("br-folder-{idx}")))
        .debug_selector(move || format!("br-folder-{dbg_key}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(14.0 + depth as f32 * 14.0))
        .pr(px(14.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .text_xs()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.toggle_branch_folder(&key_click);
            }
            cx.notify();
        }))
        .child(
            Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size(px(11.0))
            .text_color(muted),
        )
        .child(
            div()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(div().text_color(fg).child(label.to_string()))
                .child(div().text_color(muted).child("/")),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_remote_branch_row(
    idx: usize,
    full_name: &str,
    display_name: &str,
    depth: usize,
    is_sel: bool,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let checkbox =
        check.map(|c| render_ref_checkbox(format!("lchk-remote-{idx}"), full_name, c, p, cx));
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let rname = full_name.to_string();
    let rctx = full_name.to_string();
    div()
        .id(SharedString::from(format!("rbr-{idx}")))
        .debug_selector(move || format!("rbr-{idx}"))
        .h(px(BRANCH_ROW_HEIGHT))
        .w_full()
        .pl(px(22.0 + depth as f32 * 14.0))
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
        .child(
            Icon::new(IconName::GitBranch)
                .size(px(11.0))
                .text_color(if is_sel { sel_fg } else { muted }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(display_name.to_string()),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_tag_row(
    idx: usize,
    name: &str,
    display_name: &str,
    depth: usize,
    is_sel: bool,
    check: Option<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let checkbox = check.map(|c| render_ref_checkbox(format!("lchk-tag-{idx}"), name, c, p, cx));
    let fg = color_to_hsla(p.sidebar_fg);
    let warn = color_to_hsla(p.warning_fg);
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
        .pl(px(22.0 + depth as f32 * 14.0))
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
        .child(
            Icon::new(IconName::Tag)
                .size(px(11.0))
                .text_color(if is_sel { sel_fg } else { warn }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(display_name.to_string()),
        )
}
