mod branches;
pub(crate) mod changes;
mod commit;
mod files;
mod journal_stashes;
mod output;
mod repositories;
mod review;

pub use branches::render_branches_pane;
pub(crate) use changes::syntax_token_color;
pub use changes::{render_changes_pane, render_diff_body, render_diff_body_with_nav};
pub use commit::render_commit_pane;
pub use files::render_files_pane;
pub use journal_stashes::render_journal_stashes_pane;
pub use output::render_output_pane;
pub use repositories::render_repositories_pane;
pub use review::render_review_perspective;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    Context, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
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
        .bg(color_to_hsla(p.widget_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(color_to_hsla(p.sidebar_fg))
        .child(title.into())
        .when_some(right_slot, |el, r| el.child(r))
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
/// when `PaneVisibility::output` is toggled on from the `View` menu.
pub fn wrap_with_optional_output(
    app: &mut PathFinderApp,
    prefix: &'static str,
    main_content: gpui_kit::AnyElement,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let pv = app.settings.pane_visibility.clone();
    if pv.output {
        let id = SharedString::from(format!("{prefix}-outer-{}", pv.layout_mask()));
        v_resizable(id)
            .child(resizable_panel().child(main_content))
            .child(
                resizable_panel()
                    .size(px(app.settings.layout_ratios.output_pane_px))
                    .size_range(px(80.0)..px(360.0))
                    .child(render_output_pane(app, window, cx)),
            )
            .into_any_element()
    } else {
        main_content
    }
}

/// Renders the primary Working Tree perspective:
/// - Left column: Unified Repositories + Directories tree (top) & Branches/Tags (bottom)
/// - Center column: Files table (top) & Changes/Diff viewer (bottom)
/// - Right column: Commit composer (top) & Journal/Stashes (bottom)
/// - Bottom (hidden by default): Output console when enabled via `View -> Output`
pub fn render_working_tree_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();
    let show_left = pv.repositories || pv.branches;
    let show_center = pv.files || pv.changes;
    let show_right = pv.commit || pv.journal;

    let mut columns = h_resizable(SharedString::from(format!("wt-cols-{mask}")));

    if show_left {
        let mut left_stack = v_resizable(SharedString::from(format!("wt-left-{mask}")));
        if pv.repositories {
            left_stack = left_stack.child(
                resizable_panel()
                    .size(px(320.0))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }
        if pv.branches {
            left_stack =
                left_stack.child(resizable_panel().child(render_branches_pane(app, window, cx)));
        }
        columns = columns.child(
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

    if show_center {
        let mut center_stack = v_resizable(SharedString::from(format!("wt-center-{mask}")));
        if pv.files {
            center_stack = center_stack.child(
                resizable_panel()
                    .size(px(270.0))
                    .child(render_files_pane(app, window, cx)),
            );
        }
        if pv.changes {
            center_stack =
                center_stack.child(resizable_panel().child(render_changes_pane(app, window, cx)));
        }
        columns = columns.child(resizable_panel().child(center_stack));
    }

    if show_right {
        let mut right_stack = v_resizable(SharedString::from(format!("wt-right-{mask}")));
        if pv.commit {
            right_stack = right_stack.child(
                resizable_panel()
                    .size(px(240.0))
                    .child(render_commit_pane(app, window, cx)),
            );
        }
        if pv.journal {
            right_stack = right_stack
                .child(resizable_panel().child(render_journal_stashes_pane(app, window, cx)));
        }
        columns = columns.child(
            resizable_panel()
                .size(px(app
                    .settings
                    .layout_ratios
                    .right_sidebar_px
                    .clamp(190.0, 460.0)))
                .size_range(px(190.0)..px(460.0))
                .child(right_stack),
        );
    }

    wrap_with_optional_output(app, "wt", columns.into_any_element(), window, cx)
}
