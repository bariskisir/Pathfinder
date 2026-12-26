mod agents;
mod canvas;
mod commit_card;
mod commit_row;
mod details_files;
mod file_actions;
mod graph_list;
mod search_bar;
mod snapshot;

pub(crate) use commit_row::{CommitGraphRowParams, render_commit_graph_row};

use crate::git::DiffScope;
use crate::state::layout_persist::{on_split_resize, update_clamped};
use crate::state::{ColumnResizeTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{
    PaneTabSpec, render_branches_pane, render_diff_body, render_pane_tab_header, render_repositories_pane,
    wrap_with_optional_output,
};
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::collections::HashSet;

pub fn render_log_graph_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();
    let snap = snapshot::extract(app);

    let graph_header = search_bar::render_graph_header(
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
    let graph_list_el = graph_list::render_graph_list(snap.row_sizes, snap.scroll_handle, &p, cx);

    let commit_card_el = commit_card::render_commit_card(
        snap.selected_hash.as_deref(),
        snap.selected_commit.as_ref(),
        snap.commit_sig.as_ref(),
        snap.commit_note.as_deref(),
        &app.settings.date_format,
        &app.settings.time_format,
        app.settings.verbose_dates,
        &p,
        &cat,
        cx,
    );

    let selected_file_actions = snap
        .selected_hash
        .clone()
        .zip(snap.commit_files.get(snap.selected_file_idx).map(|f| f.path.clone()))
        .map(|(chash, cpath)| file_actions::render_compact_file_actions(chash, cpath, &p, &cat, cx));

    let cf_name_w = app.column_width(ColumnResizeTarget::CommitFilesName);
    let cf_mod_w = app.column_width(ColumnResizeTarget::CommitFilesMod);
    let active_drag = app.active_col_resize.map(|d| d.target);
    let files_panel = details_files::render_commit_files_panel(
        snap.selected_hash.as_deref(),
        snap.commit_files.clone(),
        snap.selected_file_idx,
        selected_file_actions,
        app.log_commit_files_scroll.clone(),
        app.focused_pane == FocusedPane::CommitFiles,
        cf_name_w,
        cf_mod_w,
        active_drag,
        &p,
        &cat,
        cx,
    );

    let empty_sel = HashSet::new();
    let active_diff = snap.commit_diffs.first();
    let diff_title = snapshot::diff_title(active_diff, snap.commit_files.get(snap.selected_file_idx), &cat);
    let diff_mode = app.settings.diff_mode;
    let diff_compact = app.settings.diff_compact;
    let word_wrap = app.settings.diff_word_wrap;
    let ignore_ws = app.settings.ignore_whitespace;

    let diff_right_controls = snapshot::render_diff_right_controls(
        active_diff,
        diff_mode,
        diff_compact,
        word_wrap,
        ignore_ws,
        &p,
        &cat,
        cx,
    );

    let diff_header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "lg-diff-tab",
            label: diff_title,
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::CommitDiff;
                cx.notify();
            })),
            on_close: None,
        }],
        app.focused_pane == FocusedPane::CommitDiff,
        Some(diff_right_controls),
        &p,
        cx,
    );

    let commit_diff_scope =
        snap.selected_hash.clone().map(DiffScope::Commit).unwrap_or(DiffScope::WorkingTreeVsHead);
    let commit_diff_view = render_diff_body(
        active_diff,
        &commit_diff_scope,
        diff_mode,
        &empty_sel,
        &p,
        &cat,
        false,
        snap.commit_diff_scroll,
        cx,
    );

    let epoch = app.layout_reset_epoch;
    let lr = app.settings.layout_ratios.clone();

    let top_right_stack = v_resizable(SharedString::from(format!("lg-top-right-{mask}-{epoch}")))
        .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.first().is_some_and(|h| update_clamped(&mut lr.lg_details_top_px, f32::from(*h), 72.0, 460.0))
        }))
        .child(
            resizable_panel()
                .size(px(lr.lg_details_top_px.clamp(72.0, 460.0)))
                .size_range(px(72.0)..px(460.0))
                .child(commit_card_el),
        )
        .child(resizable_panel().child(files_panel));

    let top_half = h_resizable(SharedString::from(format!("lg-top-h-{mask}-{epoch}")))
        .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.get(1).is_some_and(|w| update_clamped(&mut lr.lg_right_px, f32::from(*w), 260.0, 680.0))
        }))
        .child(
            resizable_panel().child(
                div().size_full().flex().flex_col().child(graph_header).child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h(px(0.0))
                        .w_full()
                        .overflow_hidden()
                        .child(graph_list_el)
                        .when(snap.loading_more && snap.loaded_count == 0, |el| {
                            el.child(crate::ui::views::render_loading_overlay(
                                "lg-graph-loading",
                                cat.t("common.loading").to_string(),
                                &p,
                            ))
                        }),
                ),
            ),
        )
        .child(
            resizable_panel()
                .size(px(lr.lg_right_px.clamp(260.0, 680.0)))
                .size_range(px(260.0)..px(680.0))
                .child(top_right_stack),
        );

    let right_area = v_resizable(SharedString::from(format!("lg-v-split-{mask}-{epoch}")))
        .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.get(1).is_some_and(|h| update_clamped(&mut lr.lg_bottom_px, f32::from(*h), 120.0, 640.0))
        }))
        .child(resizable_panel().child(top_half))
        .child(
            resizable_panel()
                .size(px(lr.lg_bottom_px.clamp(120.0, 640.0)))
                .size_range(px(120.0)..px(640.0))
                .child(
                    div()
                        .id("lg-commit-diff")
                        .debug_selector(|| "lg-commit-diff".to_string())
                        .size_full()
                        .bg(color_to_hsla(p.editor_bg))
                        .flex()
                        .flex_col()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                this.focus_pane(FocusedPane::CommitDiff, window, cx);
                                cx.notify();
                            }),
                        )
                        .child(diff_header)
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .overflow_hidden()
                                .child(commit_diff_view)
                                .when(snap.commit_diff_loading || snap.loading_commit, |el| {
                                    el.child(crate::ui::views::render_loading_overlay(
                                        "lg-diff-loading",
                                        cat.t("common.loading").to_string(),
                                        &p,
                                    ))
                                }),
                        ),
                ),
        );

    let agents = app.perspective == crate::foundation::Perspective::Agents;
    let show_bottom_left = agents || pv.branches;
    let show_left = pv.repositories || show_bottom_left;
    let layout_prefix = if agents { "ag" } else { "lg" };
    let mut main_cols = h_resizable(SharedString::from(format!("{layout_prefix}-main-{mask}-{epoch}")));
    if show_left {
        main_cols = main_cols.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.first().is_some_and(|w| update_clamped(&mut lr.left_sidebar_px, f32::from(*w), 170.0, 440.0))
        }));
        let mut left_stack = v_resizable(SharedString::from(format!("{layout_prefix}-left-{mask}-{epoch}")));
        if pv.repositories && show_bottom_left {
            left_stack = left_stack.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.first().is_some_and(|h| update_clamped(&mut lr.wt_left_top_px, f32::from(*h), 100.0, 620.0))
            }));
        }
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(lr.wt_left_top_px.clamp(100.0, 620.0)))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if agents {
            left_stack = left_stack.child(resizable_panel().child(agents::sidebar(app, cx)));
        } else if pv.branches {
            left_stack = left_stack.child(resizable_panel().child(render_branches_pane(app, window, cx)));
        }
        let sidebar_w = lr.left_sidebar_px.clamp(170.0, 440.0);
        main_cols = main_cols
            .child(resizable_panel().size(px(sidebar_w)).size_range(px(170.0)..px(440.0)).child(left_stack));
    }
    main_cols = main_cols.child(resizable_panel().child(right_area));

    wrap_with_optional_output(app, "lg", main_cols.into_any_element(), window, cx)
}
