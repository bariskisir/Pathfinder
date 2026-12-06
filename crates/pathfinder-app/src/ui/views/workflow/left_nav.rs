use super::left_reflog::render_reflog_tab;
use crate::state::{ContextMenuTarget, PathFinderApp, WorkflowNavTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::render_branches_pane;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{ReflogEntry, StashEntry};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_left_bottom(
    app: &mut PathFinderApp,
    nav_tab: WorkflowNavTab,
    stashes: &[StashEntry],
    reflog: &[ReflogEntry],
    p: &PathFinderPalette,
    cat: &Catalog,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let sb_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let nav_pill = |id: &'static str, tab: WorkflowNavTab, label: String| {
        let on = nav_tab == tab;
        div()
            .id(id)
            .px(px(4.0))
            .py(px(1.5))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_size(rems(0.6875))
            .whitespace_nowrap()
            .bg(if on {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if on { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| {
                let need_reflog = if let Some(t) = this.active_tab_mut() {
                    t.workflow_nav_tab = tab;
                    tab == WorkflowNavTab::Reflog && t.reflog_entries.is_empty()
                } else {
                    false
                };
                if need_reflog {
                    this.load_workflow_reflog_async(cx);
                }
                cx.notify();
            }))
            .child(label)
    };

    let nav_bar = div()
        .min_h(rems(1.625))
        .w_full()
        .px(px(4.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .overflow_hidden()
        .bg(color_to_hsla(p.widget_bg))
        .border_b_1()
        .border_color(border)
        .child(nav_pill(
            "wf-nav-br",
            WorkflowNavTab::Branches,
            cat.t("workflow.branches").to_string(),
        ))
        .child(nav_pill(
            "wf-nav-st",
            WorkflowNavTab::Stashes,
            format!("{} ({})", cat.t("pane.stashes"), stashes.len()),
        ))
        .child(nav_pill(
            "wf-nav-rf",
            WorkflowNavTab::Reflog,
            format!("{} ({})", cat.t("workflow.reflog"), reflog.len()),
        ));

    let body: AnyElement = match nav_tab {
        WorkflowNavTab::Branches => render_branches_pane(app, window, cx).into_any_element(),
        WorkflowNavTab::Stashes => {
            let mut sl = div()
                .id("wf-stash-scroll")
                .flex_1()
                .w_full()
                .overflow_y_scrollbar()
                .p(px(4.0))
                .flex()
                .flex_col()
                .gap(px(2.0));
            if stashes.is_empty() {
                sl = sl.child(
                    div()
                        .p(px(8.0))
                        .text_xs()
                        .text_color(muted)
                        .child(cat.t("stashes.empty").to_string()),
                );
            } else {
                for (i, st) in stashes.iter().enumerate() {
                    let s_sel = st.selector.clone();
                    let s_ctx = st.selector.clone();
                    let m_ctx = st.message.clone();
                    sl = sl.child(
                        div()
                            .id(SharedString::from(format!("wf-st-{i}")))
                            .p(px(5.0))
                            .rounded(px(3.0))
                            .cursor_pointer()
                            .text_xs()
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(t) = this.active_tab_mut() {
                                    t.workflow_show_working_tree = true;
                                }
                                this.preview_stash_diff(&s_sel, cx);
                            }))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.open_context_menu(
                                        ContextMenuTarget::Stash {
                                            selector: s_ctx.clone(),
                                            message: m_ctx.clone(),
                                        },
                                        evt.position,
                                        cx,
                                    );
                                }),
                            )
                            .child(div().text_color(fg).child(st.message.clone()))
                            .child(div().text_color(muted).child(st.selector.clone())),
                    );
                }
            }
            div()
                .size_full()
                .flex()
                .flex_col()
                .bg(sb_bg)
                .child(sl)
                .into_any_element()
        }
        WorkflowNavTab::Reflog => render_reflog_tab(reflog, p, cat, cx),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(sb_bg)
        .child(nav_bar)
        .child(div().flex_1().overflow_hidden().child(body))
}
