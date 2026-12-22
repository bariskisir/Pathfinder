mod branches;
pub(crate) mod changes;
mod commit;
mod files;
mod journal_stashes;
mod output;
pub(crate) mod pane_header;
mod repositories;
mod review;

pub use branches::render_branches_pane;
pub(crate) use changes::syntax_token_color;
pub use changes::{render_changes_pane, render_diff_body, render_diff_body_with_nav};
pub use commit::render_commit_pane;
pub use files::render_files_pane;
pub use journal_stashes::render_journal_stashes_pane;
pub use output::render_output_pane;
pub(crate) use pane_header::{PaneTabSpec, render_pane_tab_header};
pub use repositories::render_repositories_pane;
pub use review::render_review_perspective;

use crate::state::PathFinderApp;
use crate::state::layout_persist::{on_split_resize, update_clamped};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::{PathFinderPalette, WorkingTreeJournalPosition};
use pathfinder_git::FileChangeKind;

pub(crate) fn pane_header_with_slot(
    title: impl Into<SharedString>,
    p: &PathFinderPalette,
    right_slot: Option<gpui_kit::AnyElement>,
) -> impl IntoElement {
    div()
        .min_h(gpui_kit::rems(1.5625))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .justify_between()
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(color_to_hsla(p.tab_active_fg))
        .child(title.into())
        .when_some(right_slot, gpui_kit::ParentElement::child)
}

pub(crate) fn change_color(kind: FileChangeKind, p: &PathFinderPalette) -> gpui_kit::Hsla {
    match kind {
        FileChangeKind::Added => color_to_hsla(p.git_added),
        FileChangeKind::Modified | FileChangeKind::TypeChanged => color_to_hsla(p.git_modified),
        FileChangeKind::Deleted => color_to_hsla(p.git_deleted),
        FileChangeKind::Renamed | FileChangeKind::Copied => color_to_hsla(p.git_renamed),
        FileChangeKind::Untracked => color_to_hsla(p.git_untracked),
        FileChangeKind::Ignored => color_to_hsla(p.git_ignored),
        FileChangeKind::Conflict => color_to_hsla(p.git_conflict),
        FileChangeKind::Unmodified
        | FileChangeKind::AssumeUnchanged
        | FileChangeKind::SkipWorktree => color_to_hsla(p.muted_fg),
    }
}

/// Wraps any main workspace perspective with the optional bottom Output Console
/// when `PaneVisibility::output` is toggled on from the `Window` menu.
pub fn wrap_with_optional_output(
    app: &mut PathFinderApp,
    prefix: &'static str,
    main_content: gpui_kit::AnyElement,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let pv = app.settings.pane_visibility.clone();
    let epoch = app.layout_reset_epoch;
    if pv.output {
        let id = SharedString::from(format!("{prefix}-outer-{}-{epoch}", pv.layout_mask()));
        v_resizable(id)
            .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.get(1).is_some_and(|h| {
                    update_clamped(&mut lr.output_pane_px, f32::from(*h), 80.0, 360.0)
                })
            }))
            .child(resizable_panel().child(main_content))
            .child(
                resizable_panel()
                    .size(px(app
                        .settings
                        .layout_ratios
                        .output_pane_px
                        .clamp(80.0, 360.0)))
                    .size_range(px(80.0)..px(360.0))
                    .child(render_output_pane(app, window, cx)),
            )
            .into_any_element()
    } else {
        main_content
    }
}

/// Renders the primary Working Tree perspective:
/// - Left column: `Repositories` (top) & collapsible tree `Branches` (bottom)
/// - Right workspace area (split vertically):
///   - Top row: `Files` table (left) + optional `Commit` composer & `Journal / Stashes` (right, half-height)
///   - Bottom row: Full-width `Changes` split/unified diff viewer spanning beneath both `Files` and `Journal`
/// - Optional bottom `Output` console when enabled via `Window -> Output`
pub fn render_working_tree_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();
    let epoch = app.layout_reset_epoch;
    let lr = app.settings.layout_ratios.clone();
    let journal_pos = app.settings.working_tree_journal_position;
    let show_left = pv.repositories || pv.branches;
    let journal_on_right = journal_pos == WorkingTreeJournalPosition::Right && pv.journal;
    let journal_on_bottom = journal_pos == WorkingTreeJournalPosition::Bottom && pv.journal;
    let show_top_right = pv.commit || journal_on_right;
    let show_top = pv.files || show_top_right;
    let show_workspace = show_top || pv.changes || journal_on_bottom;

    let mut columns = h_resizable(SharedString::from(format!(
        "wt-cols-{mask}-{epoch}-{}",
        if journal_on_bottom { "bot" } else { "rt" }
    )));
    if show_left && show_workspace {
        columns = columns.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes.first().is_some_and(|w| {
                update_clamped(&mut lr.left_sidebar_px, f32::from(*w), 170.0, 440.0)
            })
        }));
    }

    if show_left {
        let mut left_stack = v_resizable(SharedString::from(format!("wt-left-{mask}-{epoch}")));
        if pv.repositories && pv.branches {
            left_stack = left_stack.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.first().is_some_and(|h| {
                    update_clamped(&mut lr.wt_left_top_px, f32::from(*h), 100.0, 620.0)
                })
            }));
        }
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(lr.wt_left_top_px.clamp(100.0, 620.0)))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if pv.branches {
            left_stack =
                left_stack.child(resizable_panel().child(render_branches_pane(app, window, cx)));
        }
        let sidebar_w = lr.left_sidebar_px.clamp(170.0, 440.0);
        columns = columns.child(
            resizable_panel()
                .size(px(sidebar_w))
                .size_range(px(170.0)..px(440.0))
                .child(left_stack),
        );
    }

    if show_workspace {
        let avail_h = (f32::from(window.viewport_size().height) - 120.0).max(320.0);
        let top_h = if lr.wt_top_px > 0.0 {
            lr.wt_top_px.clamp(110.0, 680.0)
        } else {
            (avail_h * 0.42).clamp(130.0, 480.0)
        };
        let mut right_rows = v_resizable(SharedString::from(format!(
            "wt-rows-{mask}-{epoch}-{}",
            if journal_on_bottom { "bot" } else { "rt" }
        )));
        if show_top && (pv.changes || journal_on_bottom) {
            right_rows = right_rows.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes
                    .first()
                    .is_some_and(|h| update_clamped(&mut lr.wt_top_px, f32::from(*h), 110.0, 680.0))
            }));
        }

        if show_top {
            let mut top_cols = h_resizable(SharedString::from(format!("wt-top-{mask}-{epoch}")));
            if pv.files && show_top_right {
                top_cols = top_cols.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                    sizes.get(1).is_some_and(|w| {
                        update_clamped(&mut lr.right_sidebar_px, f32::from(*w), 190.0, 760.0)
                    })
                }));
            }
            if pv.files {
                top_cols =
                    top_cols.child(resizable_panel().child(render_files_pane(app, window, cx)));
            }
            if show_top_right {
                let right_panel = if pv.commit && journal_on_right {
                    let commit_h = (top_h * lr.commit_pane_ratio.clamp(0.15, 0.85)).max(80.0);
                    v_resizable(SharedString::from(format!("wt-top-right-{mask}-{epoch}")))
                        .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                            if let (Some(a), Some(b)) = (sizes.first(), sizes.get(1)) {
                                let total = f32::from(*a) + f32::from(*b);
                                if total > 1.0 {
                                    let ratio = (f32::from(*a) / total).clamp(0.15, 0.85);
                                    if (lr.commit_pane_ratio - ratio).abs() >= 0.01 {
                                        lr.commit_pane_ratio = ratio;
                                        return true;
                                    }
                                }
                            }
                            false
                        }))
                        .child(
                            resizable_panel()
                                .size(px(commit_h))
                                .child(render_commit_pane(app, window, cx)),
                        )
                        .child(
                            resizable_panel().child(render_journal_stashes_pane(app, window, cx)),
                        )
                        .into_any_element()
                } else if pv.commit {
                    render_commit_pane(app, window, cx).into_any_element()
                } else {
                    render_journal_stashes_pane(app, window, cx).into_any_element()
                };
                top_cols = top_cols.child(
                    resizable_panel()
                        .size(px(lr.right_sidebar_px.clamp(190.0, 760.0)))
                        .size_range(px(190.0)..px(760.0))
                        .child(right_panel),
                );
            }
            right_rows = right_rows.child(
                resizable_panel()
                    .size(px(top_h))
                    .size_range(px(110.0)..px(680.0))
                    .child(top_cols),
            );
        }

        if pv.changes {
            right_rows =
                right_rows.child(resizable_panel().child(render_changes_pane(app, window, cx)));
        }
        if journal_on_bottom {
            right_rows = right_rows.child(
                resizable_panel()
                    .size(px(180.0))
                    .size_range(px(100.0)..px(420.0))
                    .child(render_journal_stashes_pane(app, window, cx)),
            );
        }
        columns = columns.child(resizable_panel().child(right_rows));
    }

    wrap_with_optional_output(app, "wt", columns.into_any_element(), window, cx)
}
