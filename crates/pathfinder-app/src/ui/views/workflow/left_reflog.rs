use crate::state::{ContextMenuTarget, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ReflogEntry;

pub(super) fn render_reflog_tab(
    reflog: &[ReflogEntry],
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let sb_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut rl = div()
        .id("wf-reflog-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0));

    if reflog.is_empty() {
        rl = rl.child(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(cat.t("workflow.reflog_empty").to_string()),
        );
    } else {
        for (i, entry) in reflog.iter().take(40).enumerate() {
            let h_click = entry.hash.clone();
            let h_ctx = entry.hash.clone();
            let sh_ctx = entry.short_hash.clone();
            let sub_ctx = entry.message.clone();
            rl = rl.child(
                div()
                    .id(SharedString::from(format!("wf-rf-{i}")))
                    .p(px(5.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_xs()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, evt: &ClickEvent, _, cx| {
                        if let Some(t) = this.active_tab_mut() {
                            t.workflow_show_working_tree = false;
                        }
                        if evt.click_count() >= 2 {
                            this.inspect_commit_popup(h_click.clone(), cx);
                        } else {
                            this.select_commit_in_active_tab(h_click.clone(), cx);
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.open_context_menu(
                                ContextMenuTarget::Commit {
                                    hash: h_ctx.clone(),
                                    short_hash: sh_ctx.clone(),
                                    subject: sub_ctx.clone(),
                                },
                                evt.position,
                                cx,
                            );
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(div().text_color(accent).child(entry.selector.clone()))
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_color(muted)
                                    .child(entry.short_hash.clone()),
                            ),
                    )
                    .child(div().text_color(fg).child(entry.message.clone())),
            );
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(sb_bg)
        .child(rl)
        .into_any_element()
}
