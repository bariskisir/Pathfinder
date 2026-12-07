use super::{
    render_changes_pane, render_commit_pane, render_files_pane, render_journal_stashes_pane,
    render_repositories_pane, wrap_with_optional_output,
};
use crate::state::PathFinderApp;
use crate::state::layout_persist::{on_split_resize, update_clamped};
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
    let epoch = app.layout_reset_epoch;
    let lr = app.settings.layout_ratios.clone();
    let show_left = pv.repositories;
    let show_center = pv.files;
    let show_right = pv.commit || pv.journal;
    let show_top = show_left || show_center || show_right;

    let avail_h = (f32::from(window.viewport_size().height) - 120.0).max(320.0);
    let top_h = if lr.review_top_px > 0.0 {
        lr.review_top_px.clamp(96.0, 620.0)
    } else {
        (avail_h * 0.30).clamp(110.0, 460.0)
    };
    let mut rows = v_resizable(SharedString::from(format!("rev-rows-{mask}-{epoch}")));
    if show_top && pv.changes {
        rows = rows.on_resize(on_split_resize(cx.entity(), |sizes, lr| {
            sizes
                .first()
                .is_some_and(|h| update_clamped(&mut lr.review_top_px, f32::from(*h), 96.0, 620.0))
        }));
    }

    if show_top {
        let mut top_cols = h_resizable(SharedString::from(format!("rev-top-{mask}-{epoch}")));
        let right_idx = usize::from(show_left) + usize::from(show_center);
        let col_count = right_idx + usize::from(show_right);
        if col_count >= 2 {
            top_cols = top_cols.on_resize(on_split_resize(cx.entity(), move |sizes, lr| {
                let mut changed = false;
                if show_left && let Some(w) = sizes.first() {
                    changed |= update_clamped(&mut lr.left_sidebar_px, f32::from(*w), 170.0, 440.0);
                }
                if show_right && let Some(w) = sizes.get(right_idx) {
                    changed |=
                        update_clamped(&mut lr.right_sidebar_px, f32::from(*w), 190.0, 760.0);
                }
                changed
            }));
        }

        if show_left {
            top_cols = top_cols.child(
                resizable_panel()
                    .size(px(lr.left_sidebar_px.clamp(170.0, 440.0)))
                    .size_range(px(170.0)..px(440.0))
                    .child(render_repositories_pane(app, window, cx)),
            );
        }

        if show_center {
            top_cols = top_cols.child(resizable_panel().child(render_files_pane(app, window, cx)));
        }

        if show_right {
            let right_content = if pv.commit && pv.journal {
                let commit_h = (top_h * lr.commit_pane_ratio.clamp(0.15, 0.85)).max(48.0);
                v_resizable(SharedString::from(format!("rev-top-right-{mask}-{epoch}")))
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
                    .child(resizable_panel().child(render_journal_stashes_pane(app, window, cx)))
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
                    .child(right_content),
            );
        }

        rows = rows.child(
            resizable_panel()
                .size(px(top_h))
                .size_range(px(96.0)..px(620.0))
                .child(top_cols),
        );
    }

    if pv.changes {
        rows = rows.child(resizable_panel().child(render_changes_pane(app, window, cx)));
    }

    wrap_with_optional_output(app, "rev", rows.into_any_element(), window, cx)
}
