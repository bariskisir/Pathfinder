use super::repo_row::DraggedRepoPayload;
use crate::state::{ActiveModal, ContextMenuTarget, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_header_actions(
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .id("repos-pane-groups")
                .px(px(4.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, w, cx| {
                    this.open_modal_with_defaults(
                        ActiveModal::RepoGroupsManager,
                        ("Group name", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }))
                .child(
                    Icon::new(IconName::FolderOpen)
                        .size(px(12.0))
                        .text_color(muted),
                ),
        )
        .child(
            div()
                .id("repos-pane-open")
                .px(px(4.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, _, cx| this.open_repository_picker(cx)))
                .child(Icon::new(IconName::Plus).size(px(12.0)).text_color(fg)),
        )
}

pub(super) fn render_group_header(
    g_idx: usize,
    gname: &str,
    expanded: bool,
    member_count: usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let g_toggle = gname.to_string();
    let g_ctx = gname.to_string();
    let g_drop = gname.to_string();
    div()
        .id(SharedString::from(format!("repo-grp-{g_idx}")))
        .w_full()
        .px(px(4.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(muted)
        .hover(move |s| s.bg(hover).text_color(fg))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.settings.toggle_repo_group(&g_toggle);
            this.persist_settings();
            cx.notify();
        }))
        .on_drop::<DraggedRepoPayload>(cx.listener(
            move |this, payload: &DraggedRepoPayload, _, cx| {
                this.settings.set_repo_group(&payload.path, &g_drop);
                this.persist_settings();
                cx.notify();
            },
        ))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_context_menu(
                    ContextMenuTarget::RepoGroup {
                        name: g_ctx.clone(),
                        expanded,
                    },
                    evt.position,
                    cx,
                );
            }),
        )
        .child(format!("{} {gname}", if expanded { "▾" } else { "▸" }))
        .child(format!("{member_count}"))
}
