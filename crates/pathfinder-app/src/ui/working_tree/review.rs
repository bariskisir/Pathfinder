use super::{
    render_changes_pane, render_commit_pane, render_files_pane, render_journal_stashes_pane,
    render_repositories_pane, wrap_with_optional_output,
};
use crate::state::PathFinderApp;
use gpui_kit::component::resizable::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{Context, IntoElement, ParentElement, SharedString, Window, px};

/// Renders the Review perspective with a full-width edge-to-edge Changes diff pane:
/// - Top strip: Repositories (left, without Branches/Tags), Files (center),
///   and History/Stashes (plus Commit when enabled) on the right
/// - Bottom strip: Full-width Changes diff viewer spanning left to right
/// - Bottom (optional): Output console when enabled via `View -> Output`
pub fn render_review_perspective(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let pv = app.settings.pane_visibility.clone();
    let mask = pv.layout_mask();
    let show_left = pv.repositories;
    let show_center = pv.files;
    let show_right = pv.commit || pv.journal;
    let show_top = show_left || show_center || show_right;

    let avail_h = (f32::from(window.viewport_size().height) - 120.0).max(320.0);
    let top_h = (avail_h * 0.30).clamp(110.0, 460.0);
    let mut rows = v_resizable(SharedString::from(format!("rev-rows-{mask}")));

    if show_top {
        let mut top_cols = h_resizable(SharedString::from(format!("rev-top-{mask}")));

        if show_left {
            top_cols = top_cols.child(
                resizable_panel()
                    .size(px(app
                        .settings
                        .layout_ratios
                        .left_sidebar_px
                        .clamp(170.0, 420.0)))
                    .size_range(px(170.0)..px(420.0))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }

        if show_center {
            top_cols = top_cols.child(resizable_panel().child(render_files_pane(app, window, cx)));
        }

        if show_right {
            let right_content = if pv.commit && pv.journal {
                v_resizable(SharedString::from(format!("rev-top-right-{mask}")))
                    .child(
                        resizable_panel()
                            .size(px((top_h * 0.5).max(48.0)))
                            .child(render_commit_pane(app, window, cx)),
                    )
                    .child(resizable_panel().child(render_journal_stashes_pane(app, window, cx)))
                    .into_any_element()
            } else if pv.commit {
                render_commit_pane(app, window, cx).into_any_element()
            } else {
                render_journal_stashes_pane(app, window, cx).into_any_element()
            };
            top_cols = top_cols.child(
                resizable_panel()
                    .size(px(app
                        .settings
                        .layout_ratios
                        .right_sidebar_px
                        .clamp(190.0, 460.0)))
                    .size_range(px(190.0)..px(460.0))
                    .child(right_content),
            );
        }

        rows = rows.child(
            resizable_panel()
                .size(px(top_h))
                .size_range(px(96.0)..px(560.0))
                .child(top_cols),
        );
    }

    if pv.changes {
        rows = rows.child(resizable_panel().child(render_changes_pane(app, window, cx)));
    }

    wrap_with_optional_output(app, "rev", rows.into_any_element(), window, cx)
}
