use super::commit_row::CommitGraphRowParams;
use super::commit_row::render_commit_graph_row;
use crate::state::FocusedPane;
use crate::state::LOG_ROW_HEIGHT;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::Context;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Pixels;
use gpui_kit::Size;
use gpui_kit::Styled;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_virtual_list;
use gpui_kit::div;
use pathfinder_core::PathFinderPalette;
use std::rc::Rc;

pub(super) fn render_graph_list(
    row_sizes: Rc<Vec<Size<Pixels>>>,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);

    let vlist = v_virtual_list(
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
                let is_sel = tab.is_commit_selected(&row.commit.hash);
                out.push(render_commit_graph_row(
                    CommitGraphRowParams {
                        row_id_prefix: "lg-row",
                        idx,
                        row,
                        is_selected: is_sel,
                        ahead_count,
                        row_height: LOG_ROW_HEIGHT,
                        focused_pane: FocusedPane::LogGraph,
                        date_fmt: &date_fmt,
                        time_fmt: &time_fmt,
                        verbose_dates,
                        palette: &p,
                    },
                    cx,
                ));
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
