mod canvas;
mod col_header;
mod details_files;
mod file_actions;
mod graph_list;
mod search_bar;
mod snapshot;

pub(crate) use canvas::paint_graph_lane_cell;

use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{
    render_branches_pane, render_diff_body, render_repositories_pane, wrap_with_optional_output,
};
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use pathfinder_git::DiffScope;
use std::collections::HashSet;

/// Virtualized, incrementally paginated Log Graph Perspective.
/// Handles 5,000+ / 50,000+ commit histories at 60 FPS by rendering only the
/// visible viewport slice via `v_virtual_list` with a dedicated vertical scrollbar
/// and automatic background page fetching near the bottom edge.
pub fn render_log_graph_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();
    let bg = color_to_hsla(p.editor_bg);
    let snap = snapshot::extract(app);

    let bar_el = search_bar::render_search_bar(
        app,
        snap.loaded_count,
        snap.page_offset,
        snap.has_more,
        snap.loading_more,
        snap.first_parent,
        snap.date_order,
        &snap.ref_scope,
        &p,
        &cat,
        cx,
    );
    let col_header = col_header::render_col_header(&p, &cat);
    let graph_list_el = graph_list::render_graph_list(snap.row_sizes, snap.scroll_handle, &p, cx);
    let files_col = details_files::render_commit_files_column(
        snap.selected_hash.as_deref(),
        snap.selected_commit,
        snap.commit_sig,
        snap.commit_note,
        &snap.commit_files,
        snap.selected_file_idx,
        app.log_commit_files_scroll.clone(),
        &p,
        &cat,
        cx,
    );

    let empty_sel = HashSet::new();
    let active_diff = snap.commit_diffs.first();
    let selected_file_actions = snap
        .selected_hash
        .zip(
            snap.commit_files
                .get(snap.selected_file_idx)
                .map(|f| f.path.clone()),
        )
        .map(|(chash, cpath)| {
            file_actions::render_selected_file_actions(chash, cpath, &p, &cat, cx)
        });
    let commit_diff_view = render_diff_body(
        active_diff,
        &DiffScope::WorkingTreeVsHead,
        app.settings.diff_mode,
        &empty_sel,
        &p,
        &cat,
        false,
        snap.commit_diff_scroll,
        cx,
    );

    let details = h_resizable(SharedString::from(format!("lg-details-{mask}")))
        .child(
            resizable_panel()
                .size(px(240.0))
                .size_range(px(200.0)..px(440.0))
                .child(files_col),
        )
        .child(
            resizable_panel().child(
                div()
                    .id("lg-commit-diff")
                    .debug_selector(|| "lg-commit-diff".to_string())
                    .size_full()
                    .bg(bg)
                    .flex()
                    .flex_col()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.focus_pane(FocusedPane::CommitDiff, window, cx);
                            cx.notify();
                        }),
                    )
                    .when_some(selected_file_actions, |el, bar| el.child(bar))
                    .child(commit_diff_view),
            ),
        );

    let center = v_resizable(SharedString::from(format!("lg-v-split-{mask}")))
        .child(
            resizable_panel().size(px(400.0)).child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(bar_el)
                    .child(col_header)
                    .child(graph_list_el),
            ),
        )
        .child(resizable_panel().child(details));

    let show_left = pv.repositories || pv.branches;
    let mut main_cols = h_resizable(SharedString::from(format!("lg-main-{mask}")));
    if show_left {
        let mut left_stack = v_resizable(SharedString::from(format!("lg-left-{mask}")));
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(260.0))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if pv.branches {
            left_stack =
                left_stack.child(resizable_panel().child(render_branches_pane(app, window, cx)));
        }
        main_cols = main_cols.child(
            resizable_panel()
                .size(px(app
                    .settings
                    .layout_ratios
                    .left_sidebar_px
                    .clamp(170.0, 420.0)))
                .size_range(px(170.0)..px(420.0))
                .child(left_stack),
        );
    }
    main_cols = main_cols.child(resizable_panel().child(center));

    wrap_with_optional_output(app, "lg", main_cols.into_any_element(), window, cx)
}
