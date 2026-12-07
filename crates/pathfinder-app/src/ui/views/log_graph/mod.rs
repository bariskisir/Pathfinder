mod canvas;
mod commit_card;
mod details_files;
mod file_actions;
mod graph_list;
mod search_bar;
mod snapshot;

pub(crate) use canvas::paint_graph_lane_cell;

use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::truncate_header_path;
use crate::ui::working_tree::changes::underlined_toggle;
use crate::ui::working_tree::{
    PaneTabSpec, render_branches_pane, render_diff_body, render_pane_tab_header,
    render_repositories_pane, wrap_with_optional_output,
};
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    Styled, Window, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::DiffViewMode;
use pathfinder_git::DiffScope;
use std::collections::HashSet;

/// Virtualized, incrementally paginated Log Graph Perspective matching Screenshot 183:
/// - Left column: `Repositories` (top) & checkbox-filtered collapsible `Branches` tree (bottom)
/// - Top-Center: `Graph` pane with combined filter/nav header and clean graph rows
/// - Top-Right: stacked `Commit` metadata card (upper) & `Files` table (`Name | Modification | Relative Directory`, lower)
/// - Bottom full-width: `Changes of <file> (<State>)` split/unified diff viewer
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
    let border = color_to_hsla(p.border);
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
        .zip(
            snap.commit_files
                .get(snap.selected_file_idx)
                .map(|f| f.path.clone()),
        )
        .map(|(chash, cpath)| {
            file_actions::render_compact_file_actions(chash, cpath, &p, &cat, cx)
        });

    let files_panel = details_files::render_commit_files_panel(
        snap.selected_hash.as_deref(),
        &snap.commit_files,
        snap.selected_file_idx,
        selected_file_actions,
        app.log_commit_files_scroll.clone(),
        app.focused_pane == FocusedPane::CommitFiles,
        &p,
        &cat,
        cx,
    );

    let empty_sel = HashSet::new();
    let active_diff = snap.commit_diffs.first();
    let selected_cf = snap.commit_files.get(snap.selected_file_idx);

    let diff_title = match (active_diff, selected_cf) {
        (Some(fd), Some(cf)) => {
            let short = truncate_header_path(fd.display_path(), 48);
            cat.tf(
                "changes.of_file",
                &[("file", &short), ("state", cf.status.label())],
            )
        }
        (Some(fd), None) => {
            let short = truncate_header_path(fd.display_path(), 48);
            let st = if fd.is_new_file {
                "Added"
            } else if fd.is_deleted_file {
                "Deleted"
            } else if fd.is_renamed {
                "Renamed"
            } else {
                "Modified"
            };
            cat.tf("changes.of_file", &[("file", &short), ("state", st)])
        }
        _ => cat.t("pane.changes").to_string(),
    };

    let diff_mode = app.settings.diff_mode;
    let diff_compact = app.settings.diff_compact;
    let word_wrap = app.settings.diff_word_wrap;
    let ignore_ws = app.settings.ignore_whitespace;

    let diff_right_controls = div()
        .flex()
        .items_center()
        .gap(px(3.0))
        .when_some(
            active_diff.map(|d| (d.additions, d.deletions)),
            |el, (a, d)| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .pr(px(4.0))
                        .text_size(rems(0.6875))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(
                            div()
                                .text_color(color_to_hsla(p.git_added))
                                .child(format!("+{a}")),
                        )
                        .child(
                            div()
                                .text_color(color_to_hsla(p.git_deleted))
                                .child(format!("-{d}")),
                        ),
                )
                .child(div().w(px(1.0)).h(px(14.0)).bg(border))
            },
        )
        .child(underlined_toggle(
            "lg-diff-unified",
            cat.t("changes.unified").to_string(),
            diff_mode == DiffViewMode::Unified,
            &p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Unified, cx)),
        ))
        .child(underlined_toggle(
            "lg-diff-split",
            cat.t("changes.side_by_side").to_string(),
            diff_mode == DiffViewMode::Split,
            &p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Split, cx)),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "lg-diff-compact",
            cat.t("changes.compact").to_string(),
            diff_compact,
            &p,
            cx,
            Box::new(PathFinderApp::toggle_diff_compact),
        ))
        .child(underlined_toggle(
            "lg-diff-wrap",
            cat.t("changes.word_wrap").to_string(),
            word_wrap,
            &p,
            cx,
            Box::new(PathFinderApp::toggle_diff_word_wrap),
        ))
        .child(underlined_toggle(
            "lg-diff-ws",
            cat.t("changes.ignore_ws").to_string(),
            ignore_ws,
            &p,
            cx,
            Box::new(PathFinderApp::toggle_ignore_whitespace),
        ))
        .into_any_element();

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

    let commit_diff_view = render_diff_body(
        active_diff,
        &DiffScope::WorkingTreeVsHead,
        diff_mode,
        &empty_sel,
        &p,
        &cat,
        false,
        snap.commit_diff_scroll,
        cx,
    );

    // Top-Right vertical split: Commit metadata card (upper) + Changed Files table (lower)
    let top_right_stack = v_resizable(SharedString::from(format!("lg-top-right-{mask}")))
        .child(
            resizable_panel()
                .size(px(195.0))
                .size_range(px(120.0)..px(380.0))
                .child(commit_card_el),
        )
        .child(resizable_panel().child(files_panel));

    // Top half horizontal split: Graph (center) + Commit/Files stack (right)
    let top_half = h_resizable(SharedString::from(format!("lg-top-h-{mask}")))
        .child(
            resizable_panel().child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(graph_header)
                    .child(graph_list_el),
            ),
        )
        .child(
            resizable_panel()
                .size(px(390.0))
                .size_range(px(260.0)..px(640.0))
                .child(top_right_stack),
        );

    // Right main area vertical split: Top half (Graph + Commit/Files) + Bottom full-width Changes
    let right_area = v_resizable(SharedString::from(format!("lg-v-split-{mask}")))
        .child(resizable_panel().size(px(410.0)).child(top_half))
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
                    .child(diff_header)
                    .child(commit_diff_view),
            ),
        );

    let show_left = pv.repositories || pv.branches;
    let mut main_cols = h_resizable(SharedString::from(format!("lg-main-{mask}")));
    if show_left {
        let mut left_stack = v_resizable(SharedString::from(format!("lg-left-{mask}")));
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(250.0))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if pv.branches {
            left_stack =
                left_stack.child(resizable_panel().child(render_branches_pane(app, window, cx)));
        }
        let sidebar_w = app
            .settings
            .layout_ratios
            .left_sidebar_px
            .max(220.0)
            .clamp(180.0, 420.0);
        main_cols = main_cols.child(
            resizable_panel()
                .size(px(sidebar_w))
                .size_range(px(170.0)..px(440.0))
                .child(left_stack),
        );
    }
    main_cols = main_cols.child(resizable_panel().child(right_area));

    wrap_with_optional_output(app, "lg", main_cols.into_any_element(), window, cx)
}
