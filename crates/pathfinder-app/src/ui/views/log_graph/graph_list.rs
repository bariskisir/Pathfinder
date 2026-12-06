use super::canvas::paint_graph_lane_cell;
use crate::state::{ContextMenuTarget, FocusedPane, LOG_ROW_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, SharedString, Size, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::RefKind;
use std::rc::Rc;

pub(super) fn render_graph_list(
    row_sizes: Rc<Vec<Size<Pixels>>>,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "log-graph-vlist",
        row_sizes,
        move |this, range, _window, cx| {
            // Dynamic scroll-edge paging: when user scrolls past top to the bottom of the
            // 100-commit page, seamlessly swap to the next 100-commit page (never bloating memory).
            let should_advance_page = this.active_tab().is_some_and(|t| {
                t.log_has_more
                    && !t.log_loading_more
                    && !t.log_graph.is_empty()
                    && range.start > 0
                    && range.end >= t.log_graph.len()
            });
            if should_advance_page {
                cx.spawn(async move |this, cx| {
                    let _ = this.update(cx, |app, cx| app.load_next_log_page(cx));
                })
                .detach();
            }

            let p = this.palette.clone();
            let bg = color_to_hsla(p.editor_bg);
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let accent = color_to_hsla(p.accent_blue);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let row_border = color_to_hsla(p.sidebar_bg);

            let Some(tab) = this.active_tab() else {
                return Vec::new();
            };
            let sel_hash = tab.selected_commit_hash.as_deref();
            let end = range.end.min(tab.log_graph.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, row) in tab.log_graph.iter().enumerate().take(end).skip(range.start) {
                let c = &row.commit;
                let is_sel = sel_hash == Some(c.hash.as_str());
                let hash_click = c.hash.clone();
                let hash_ctx = c.hash.clone();
                let short_ctx = c.short_hash.clone();
                let subj_ctx = c.subject.clone();
                let row_clone = row.clone();
                let palette_canvas = p.clone();
                let graph_w = ((row.max_lanes.max(2) as f32) * 14.0 + 16.0).min(180.0);

                let date_str = chrono::DateTime::from_timestamp(c.author_timestamp, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_default();

                let mut ref_pills = div().flex().items_center().gap(px(4.0)).flex_shrink_0();
                for r in &c.refs {
                    let pill_bg = match r.kind {
                        RefKind::Head | RefKind::LocalBranch => color_to_hsla(p.graph_ref_local),
                        RefKind::RemoteBranch => color_to_hsla(p.graph_ref_remote),
                        RefKind::Tag => color_to_hsla(p.graph_ref_base),
                    };
                    ref_pills = ref_pills.child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(pill_bg)
                            .text_color(gpui_kit::white())
                            .text_xs()
                            .whitespace_nowrap()
                            .child(if r.is_current {
                                format!("● {}", r.name)
                            } else {
                                r.name.clone()
                            }),
                    );
                }

                out.push(
                    div()
                        .id(SharedString::from(format!("lg-row-{idx}")))
                        .debug_selector(move || format!("lg-row-{idx}"))
                        .h(px(LOG_ROW_HEIGHT))
                        .w_full()
                        .pl(px(6.0))
                        .pr(px(14.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .cursor_pointer()
                        .text_xs()
                        .border_b_1()
                        .border_color(row_border)
                        .bg(if is_sel { sel_bg } else { bg })
                        .text_color(if is_sel { sel_fg } else { fg })
                        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                            this.focus_pane(FocusedPane::LogGraph, w, cx);
                            if evt.click_count() >= 2 {
                                this.inspect_commit_popup(hash_click.clone(), cx);
                            } else {
                                this.select_commit_in_active_tab(hash_click.clone(), cx);
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.focus_pane(FocusedPane::LogGraph, w, cx);
                                this.select_commit_in_active_tab(hash_ctx.clone(), cx);
                                this.open_context_menu(
                                    ContextMenuTarget::Commit {
                                        hash: hash_ctx.clone(),
                                        short_hash: short_ctx.clone(),
                                        subject: subj_ctx.clone(),
                                    },
                                    evt.position,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .w(px(graph_w))
                                .h_full()
                                .flex_shrink_0()
                                .child(paint_graph_lane_cell(row_clone, palette_canvas, is_sel)),
                        )
                        .child(ref_pills)
                        .child(
                            div()
                                .flex_1()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(c.subject.clone()),
                        )
                        .child(
                            div()
                                .w(px(110.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if is_sel { sel_fg } else { muted })
                                .child(c.author_name.clone()),
                        )
                        .child(
                            div()
                                .w(px(62.0))
                                .font_family("Consolas")
                                .text_color(if is_sel { sel_fg } else { accent })
                                .child(c.short_hash.clone()),
                        )
                        .child(
                            div()
                                .w(px(108.0))
                                .text_color(if is_sel { sel_fg } else { muted })
                                .child(date_str),
                        ),
                );
            }
            out
        },
    )
    .track_scroll(&scroll_handle);

    div()
        .id("log-graph-container")
        .debug_selector(|| "log-graph-container".to_string())
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .child(vlist)
        .vertical_scrollbar(&scroll_handle)
}
