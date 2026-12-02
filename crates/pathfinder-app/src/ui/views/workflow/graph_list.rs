use super::graph_rows::render_wf_vlist;
use crate::state::{FocusedPane, LOG_PAGE_SIZE, PathFinderApp, WORKFLOW_WT_ROW_HEIGHT};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use crate::ui::working_tree::pane_header_with_slot;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Size, Stateful,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_center_top(
    loaded_count: usize,
    page_offset: usize,
    has_more: bool,
    loading_more: bool,
    wf_row_sizes: Rc<Vec<Size<Pixels>>>,
    wf_scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let wf_vlist = render_wf_vlist(wf_row_sizes, &wf_scroll_handle, cx);

    let graph_list = div()
        .id("wf-graph-container")
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .child(wf_vlist)
        .vertical_scrollbar(&wf_scroll_handle);

    let page_sz_s = LOG_PAGE_SIZE.to_string();
    let wf_title = if loaded_count == 0 {
        let zero = "0".to_string();
        format!(
            "{} ({})",
            cat.t("workflow.graph_header"),
            cat.tf("workflow.commits_loaded", &[("loaded", &zero)])
        )
    } else {
        let start_s = (page_offset + 1).to_string();
        let end_s = (page_offset + loaded_count).to_string();
        let suffix = if has_more { "+" } else { "" };
        format!(
            "{} ({}{suffix})",
            cat.t("workflow.graph_header"),
            cat.tf("log.page_range", &[("start", &start_s), ("end", &end_s)])
        )
    };

    let wf_paging_controls = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .when(page_offset > 0, |el| {
            el.child(pill_btn(
                "wf-page-first".into(),
                "« 1".to_string(),
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_first_log_page(cx)),
            ))
            .child(pill_btn(
                "wf-page-prev".into(),
                cat.tf("log.prev_page", &[("count", &page_sz_s)]),
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_prev_log_page(cx)),
            ))
        })
        .when(has_more, |el| {
            el.child(pill_btn(
                "wf-page-next".into(),
                if loading_more {
                    cat.t("common.loading").to_string()
                } else {
                    cat.tf("log.next_page", &[("count", &page_sz_s)])
                },
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_next_log_page(cx)),
            ))
        })
        .into_any_element();

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .child(pane_header_with_slot(wf_title, p, Some(wf_paging_controls)))
        .child(graph_list)
}

pub(super) fn render_local_changes_row(
    show_wt: bool,
    status_counts: (usize, usize, usize, usize),
    p: &PathFinderPalette,
    cat_v: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> Stateful<Div> {
    let sb_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let (staged_cnt, unstaged_cnt, untracked_cnt, _) = status_counts;
    let total_local = staged_cnt + unstaged_cnt + untracked_cnt;

    div()
        .id("wf-wt-row")
        .debug_selector(|| "wf-wt-row".to_string())
        .h(px(WORKFLOW_WT_ROW_HEIGHT))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .text_xs()
        .border_b_1()
        .border_color(border)
        .bg(if show_wt { sel_bg } else { sb_bg })
        .text_color(if show_wt { sel_fg } else { fg })
        .hover(move |s| if show_wt { s.bg(sel_bg) } else { s.bg(hover) })
        .on_click(cx.listener(|this, _, w, cx| {
            this.focus_pane(FocusedPane::WorkflowGraph, w, cx);
            if let Some(t) = this.active_tab_mut() {
                t.workflow_show_working_tree = true;
            }
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(
                    div()
                        .text_color(if show_wt {
                            sel_fg
                        } else {
                            color_to_hsla(p.git_modified)
                        })
                        .child("◉"),
                )
                .child(format!(
                    "{} ({total_local})",
                    cat_v.t("workflow.local_changes")
                )),
        )
        .child(
            div()
                .text_color(if show_wt { sel_fg } else { muted })
                .child(format!(
                    "{staged_cnt} {} · {unstaged_cnt} {} · {untracked_cnt} {}",
                    cat_v.t("status.staged"),
                    cat_v.t("status.modified"),
                    cat_v.t("status.untracked"),
                )),
        )
}
