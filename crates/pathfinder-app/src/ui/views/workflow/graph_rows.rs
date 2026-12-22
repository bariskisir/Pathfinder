use super::graph_list::render_local_changes_row;
use crate::state::FocusedPane;
use crate::state::PathFinderApp;
use crate::state::WORKFLOW_ROW_HEIGHT;
use crate::ui::views::log_graph::CommitGraphRowParams;
use crate::ui::views::log_graph::render_commit_graph_row;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::Pixels;
use gpui_kit::Size;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::v_virtual_list;
use std::rc::Rc;

pub(super) fn render_wf_vlist(
    wf_row_sizes: Rc<Vec<Size<Pixels>>>,
    wf_scroll_handle: &VirtualListScrollHandle,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    v_virtual_list(
        cx.entity(),
        "wf-graph-vlist",
        wf_row_sizes,
        move |this, range, _window, cx| {
            let should_advance_page = this.active_tab().is_some_and(|t| {
                t.log_has_more
                    && !t.log_loading_more
                    && !t.log_graph.is_empty()
                    && range.start > 1
                    && range.end > t.log_graph.len()
            });
            if should_advance_page {
                cx.spawn(async move |this, cx| {
                    let _ = this.update(cx, crate::state::PathFinderApp::load_next_log_page);
                })
                .detach();
            }

            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
            let date_fmt = this.settings.date_format.clone();
            let time_fmt = this.settings.time_format.clone();
            let verbose_dates = this.settings.verbose_dates;

            let Some(tab) = this.active_tab() else {
                return Vec::new();
            };

            let ahead_count = tab.status.branch.ahead;
            let total_rows = tab.log_graph.len() + 1;
            let end = range.end.min(total_rows);
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for vis_idx in range.start..end {
                if vis_idx == 0 {
                    out.push(render_local_changes_row(
                        tab.workflow_show_working_tree,
                        tab.status_counts,
                        &p,
                        &cat_v,
                        cx,
                    ));
                    continue;
                }

                let idx = vis_idx - 1;
                let row = &tab.log_graph[idx];
                let is_sel =
                    !tab.workflow_show_working_tree && tab.is_commit_selected(&row.commit.hash);
                out.push(render_commit_graph_row(
                    CommitGraphRowParams {
                        row_id_prefix: "wf-row",
                        idx,
                        row,
                        is_selected: is_sel,
                        ahead_count,
                        row_height: WORKFLOW_ROW_HEIGHT,
                        focused_pane: FocusedPane::WorkflowGraph,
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
    .track_scroll(wf_scroll_handle)
}
