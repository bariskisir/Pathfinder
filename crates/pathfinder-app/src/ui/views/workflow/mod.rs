mod commit_panes;
mod graph_list;
mod graph_rows;
mod left_nav;
mod left_reflog;

use crate::state::layout_persist::{on_split_resize, update_clamped};
use crate::state::{PathFinderApp, WorkflowNavTab};
use crate::ui::working_tree::{
    render_commit_pane, render_repositories_pane, wrap_with_optional_output,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, IntoElement, ParentElement, SharedString, Window, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// Unified Workflow Perspective with virtualized commit history graph:
/// - Left column: Merged Repositories + Directories (top) & Branches / Stashes / Reflog (bottom)
/// - Center column: Virtualized Working Tree + Commit History Graph (top) & Changes / Diff (bottom)
/// - Right column: Files / Commit Files (top) & Commit Composer (bottom)
/// - Bottom (optional via View -> Output): Output Console
pub fn render_workflow_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();

    let (
        nav_tab,
        show_wt,
        loaded_count,
        page_offset,
        has_more,
        loading_more,
        wf_row_sizes,
        wf_scroll_handle,
        commit_diff_scroll,
        stashes,
        reflog,
        selected_hash,
        commit_files,
        commit_diffs,
        selected_file_idx,
    ) = app
        .active_tab()
        .map(|t| {
            (
                t.workflow_nav_tab,
                t.workflow_show_working_tree,
                t.log_graph.len(),
                t.log_page_offset,
                t.log_has_more,
                t.log_loading_more,
                t.workflow_graph_row_sizes.clone(),
                t.workflow_graph_scroll_handle.clone(),
                t.commit_diff_scroll_handle.clone(),
                t.stashes.clone(),
                t.reflog_entries.clone(),
                t.selected_commit_hash.clone(),
                t.selected_commit_files.clone(),
                t.selected_commit_diffs.clone(),
                t.selected_commit_file_idx,
            )
        })
        .unwrap_or_else(|| {
            (
                WorkflowNavTab::Branches,
                true,
                0,
                0,
                false,
                false,
                Rc::new(Vec::new()),
                VirtualListScrollHandle::new(),
                VirtualListScrollHandle::new(),
                Rc::new(Vec::new()),
                Rc::new(Vec::new()),
                None,
                Rc::new(Vec::new()),
                Rc::new(Vec::new()),
                0,
            )
        });

    let left_bottom =
        left_nav::render_left_bottom(app, nav_tab, &stashes, &reflog, &p, &cat, window, cx);
    let center_top = graph_list::render_center_top(
        loaded_count,
        page_offset,
        has_more,
        loading_more,
        wf_row_sizes,
        wf_scroll_handle,
        &p,
        &cat,
        cx,
    );
    let center_bottom = commit_panes::render_center_bottom(
        app,
        show_wt,
        &commit_diffs,
        commit_diff_scroll,
        &p,
        &cat,
        window,
        cx,
    );
    let right_top = commit_panes::render_right_top(
        app,
        show_wt,
        selected_hash,
        &commit_files,
        selected_file_idx,
        &p,
        &cat,
        window,
        cx,
    );

    let show_left = pv.repositories || pv.branches;
    let show_right = pv.files || pv.commit;
    let epoch = app.layout_reset_epoch;
    let lr = app.settings.layout_ratios.clone();
    let right_col_idx = usize::from(show_left) + 1;

    let mut columns = h_resizable(SharedString::from(format!("wf-cols-{mask}-{epoch}")));
    if show_left || show_right {
        columns = columns.on_resize(on_split_resize(cx.entity(), move |sizes, lr| {
            let mut changed = false;
            if show_left && let Some(w) = sizes.first() {
                changed |= update_clamped(&mut lr.left_sidebar_px, f32::from(*w), 170.0, 440.0);
            }
            if show_right && let Some(w) = sizes.get(right_col_idx) {
                changed |= update_clamped(&mut lr.wf_right_px, f32::from(*w), 200.0, 640.0);
            }
            changed
        }));
    }

    if show_left {
        let mut left_stack = v_resizable(SharedString::from(format!("wf-left-{mask}-{epoch}")));
        if pv.repositories && pv.branches {
            left_stack = left_stack.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.first().is_some_and(|h| {
                    update_clamped(&mut lr.wf_left_top_px, f32::from(*h), 100.0, 620.0)
                })
            }));
        }
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(lr.wf_left_top_px.clamp(100.0, 620.0)))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if pv.branches {
            left_stack = left_stack.child(resizable_panel().child(left_bottom));
        }
        columns = columns.child(
            resizable_panel()
                .size(px(lr.left_sidebar_px.clamp(170.0, 440.0)))
                .size_range(px(170.0)..px(440.0))
                .child(left_stack),
        );
    }

    let mut center_stack = v_resizable(SharedString::from(format!("wf-center-{mask}-{epoch}")));
    if pv.changes {
        center_stack = center_stack.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.first().is_some_and(|h| {
                update_clamped(&mut lr.wf_center_top_px, f32::from(*h), 120.0, 680.0)
            })
        }));
    }
    let center_stack = center_stack
        .child(
            resizable_panel()
                .size(px(lr.wf_center_top_px.clamp(120.0, 680.0)))
                .child(center_top),
        )
        .when(pv.changes, |el| {
            el.child(resizable_panel().child(center_bottom))
        });
    columns = columns.child(resizable_panel().child(center_stack));

    if show_right {
        let mut right_stack = v_resizable(SharedString::from(format!("wf-right-{mask}-{epoch}")));
        if pv.files && pv.commit {
            right_stack = right_stack.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.first().is_some_and(|h| {
                    update_clamped(&mut lr.wf_right_top_px, f32::from(*h), 100.0, 620.0)
                })
            }));
        }
        if pv.files {
            right_stack = right_stack.child(
                resizable_panel()
                    .size(px(lr.wf_right_top_px.clamp(100.0, 620.0)))
                    .child(right_top),
            );
        }
        if pv.commit {
            right_stack =
                right_stack.child(resizable_panel().child(render_commit_pane(app, window, cx)));
        }
        columns = columns.child(
            resizable_panel()
                .size(px(lr.wf_right_px.clamp(200.0, 640.0)))
                .size_range(px(200.0)..px(640.0))
                .child(right_stack),
        );
    }

    wrap_with_optional_output(app, "wf", columns.into_any_element(), window, cx)
}
