use super::canvas::paint_graph_lane_cell;
use crate::state::{FocusedPane, LOG_ROW_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::{format_human_date, format_subject_inline, render_author_monogram};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, SharedString, Size, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px, rems,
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

    let vlist =
        v_virtual_list(
            cx.entity(),
            "log-graph-vlist",
            row_sizes,
            move |this, range, _window, cx| {
                // Dynamic scroll-edge paging: seamlessly advance to next 100-commit page at bottom edge.
                let should_advance_page = this.active_tab().is_some_and(|t| {
                    t.log_has_more
                        && !t.log_loading_more
                        && !t.log_graph.is_empty()
                        && range.start > 0
                        && range.end >= t.log_graph.len()
                });
                if should_advance_page {
                    cx.spawn(async move |this, cx| {
                        let _ = this.update(cx, crate::state::PathFinderApp::load_next_log_page);
                    })
                    .detach();
                }

                let p = this.palette.clone();
                let bg = color_to_hsla(p.editor_bg);
                let fg = color_to_hsla(p.editor_fg);
                let muted = color_to_hsla(p.muted_fg);
                let sel_bg = color_to_hsla(p.list_active_selection_bg);
                let sel_fg = color_to_hsla(p.list_active_selection_fg);
                let hover = color_to_hsla(p.list_hover_bg);
                let row_border = color_to_hsla(p.border).opacity(0.35);
                let date_fmt = this.settings.date_format.clone();
                let time_fmt = this.settings.time_format.clone();
                let verbose_dates = this.settings.verbose_dates;

                let Some(tab) = this.active_tab() else {
                    return Vec::new();
                };
                let ahead_count = tab.status.branch.ahead;
                let end = range.end.min(tab.log_graph.len());
                let mut out = Vec::with_capacity(end.saturating_sub(range.start));

                for (idx, row) in tab.log_graph.iter().enumerate().take(end).skip(range.start) {
                    let c = &row.commit;
                    let is_sel = tab.is_commit_selected(&c.hash);
                    let hash_click = c.hash.clone();
                    let hash_ctx = c.hash.clone();
                    let short_ctx = c.short_hash.clone();
                    let subj_ctx = c.subject.clone();
                    let row_clone = row.clone();
                    let palette_canvas = p.clone();
                    let graph_w = ((row.max_lanes.max(2) as f32) * 14.0 + 16.0).min(180.0);

                    let date_str =
                        format_human_date(c.author_timestamp, &date_fmt, &time_fmt, verbose_dates);

                    let mut ref_pills = div().flex().items_center().gap(px(4.0)).flex_shrink_0();
                    for r in &c.refs {
                        match r.kind {
                            RefKind::Head | RefKind::LocalBranch => {
                                let pill_bg = color_to_hsla(p.graph_ref_local);
                                let label = if r.is_current && ahead_count > 0 {
                                    format!("+{ahead_count} ▶ {}", r.name)
                                } else if r.is_current {
                                    format!("▶ {}", r.name)
                                } else {
                                    r.name.clone()
                                };
                                ref_pills = ref_pills.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(0.5))
                                        .rounded(px(3.0))
                                        .bg(pill_bg)
                                        .text_color(gpui_kit::white())
                                        .text_size(rems(0.6875))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .whitespace_nowrap()
                                        .child(label),
                                );
                            }
                            RefKind::RemoteBranch => {
                                let rem_col = color_to_hsla(p.graph_ref_remote);
                                let mut rem_bg = rem_col;
                                rem_bg.a = 0.18;
                                ref_pills = ref_pills.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(0.5))
                                        .rounded(px(3.0))
                                        .bg(rem_bg)
                                        .border_1()
                                        .border_color(rem_col)
                                        .text_color(if is_sel { sel_fg } else { fg })
                                        .text_size(rems(0.6875))
                                        .whitespace_nowrap()
                                        .child(r.name.clone()),
                                );
                            }
                            RefKind::Tag => {
                                let tag_col = color_to_hsla(p.graph_ref_base);
                                let mut tag_bg = tag_col;
                                tag_bg.a = 0.22;
                                ref_pills = ref_pills.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(0.5))
                                        .rounded(px(3.0))
                                        .bg(tag_bg)
                                        .border_1()
                                        .border_color(tag_col)
                                        .text_color(if is_sel { sel_fg } else { tag_col })
                                        .text_size(rems(0.6875))
                                        .whitespace_nowrap()
                                        .child(format!("‹ {}", r.name)),
                                );
                            }
                        }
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
                            .gap(px(6.0))
                            .cursor_pointer()
                            .text_xs()
                            .border_b_1()
                            .border_color(row_border)
                            .bg(if is_sel { sel_bg } else { bg })
                            .text_color(if is_sel { sel_fg } else { fg })
                            .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                            .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                                this.handle_commit_row_click(
                                    hash_click.clone(),
                                    FocusedPane::LogGraph,
                                    evt,
                                    w,
                                    cx,
                                );
                            }))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                    cx.stop_propagation();
                                    this.handle_commit_row_right_click(
                                        hash_ctx.clone(),
                                        short_ctx.clone(),
                                        subj_ctx.clone(),
                                        FocusedPane::LogGraph,
                                        evt.position,
                                        w,
                                        cx,
                                    );
                                }),
                            )
                            .child(
                                div().w(px(graph_w)).h_full().flex_shrink_0().child(
                                    paint_graph_lane_cell(row_clone, palette_canvas, is_sel),
                                ),
                            )
                            .when(!c.refs.is_empty(), |el| el.child(ref_pills))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(format_subject_inline(&c.subject)),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(render_author_monogram(&c.author_name, 16.0, &p))
                                    .child(
                                        div()
                                            .w(px(110.0))
                                            .text_right()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_size(rems(0.6875))
                                            .text_color(if is_sel { sel_fg } else { muted })
                                            .child(date_str),
                                    ),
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
