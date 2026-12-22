pub mod blame;
pub(crate) mod code_editor_pane;
mod common;
mod compare;
pub(crate) mod conflict_solver;
pub(crate) mod diff_gutter;
pub(crate) mod editor_highlighter;
pub(crate) mod file_compare;
mod file_history;
mod grep_search;
pub mod index_editor;
mod interactive_rebase;
mod investigate;
mod log_graph;
pub mod overview_ruler;
mod reflog;
mod review_board;
pub(crate) mod split_diff;
mod styled_code;
mod workflow;
pub(crate) mod wrap;

pub(crate) use common::{pill_btn, special_header, toggle_pill_btn, truncate_header_path};
pub use log_graph::render_log_graph_perspective;
pub(crate) use styled_code::render_styled_code_text;
pub use workflow::render_workflow_perspective;
pub(crate) use wrap::{
    display_char_len, estimate_split_cols, wrapped_line_height, wrapped_text_height,
};

use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::{Context, IntoElement, Window};

/// Dispatches any active specialized tool view (File Compare, Conflict Solver, Index Editor,
/// Blame, File History, Grep Search, Interactive Rebase, Reflog, Compare Refs).
pub fn render_special_view(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<gpui_kit::AnyElement> {
    let sync_conflict = app.conflict_manual_edit && !app.conflict_editor_synced;
    let mut synced_editor_text: Option<(String, String, bool)> = None;
    if let Some(tab) = app.active_tab_mut() {
        match &mut tab.special_view {
            ActiveSpecialView::FileCompare {
                path,
                right_content,
                editing_right,
                editor_synced,
                ..
            } if *editing_right && !*editor_synced => {
                *editor_synced = true;
                synced_editor_text = Some((path.clone(), right_content.clone(), false));
            }
            ActiveSpecialView::ConflictSolver(doc) if sync_conflict => {
                synced_editor_text = Some((doc.path.clone(), doc.render_merged_result(), true));
            }
            _ => {}
        }
    }
    if let Some((path, text, is_conflict)) = synced_editor_text {
        if is_conflict {
            app.conflict_editor_synced = true;
            app.code_editor_input.update(cx, |s, cx| {
                s.set_highlighter(path, cx);
                s.set_value(text, window, cx);
            });
        } else {
            app.syncing_fc_editor = true;
            app.code_editor_input.update(cx, |s, cx| {
                s.set_highlighter(path, cx);
                s.set_value(text, window, cx);
            });
            app.syncing_fc_editor = false;
            app.load_inline_line_at_x(0, None, 0.0, true, window, cx);
        }
    }
    let view = app.active_tab()?.special_view.clone();
    match view {
        ActiveSpecialView::None => None,
        ActiveSpecialView::FileCompare {
            path,
            left_label,
            right_label,
            left_content,
            right_content,
            diffs,
            scope,
            current_change_idx,
            compact,
            word_wrap,
            editing_right,
            editor_synced: _,
            overview_ruler,
        } => Some(
            file_compare::render_file_compare_view(
                app,
                file_compare::FileCompareViewData {
                    path,
                    left_label,
                    right_label,
                    left_content,
                    right_content,
                    diffs,
                    scope,
                    current_change_idx,
                    compact,
                    word_wrap,
                    editing_right,
                    overview_ruler,
                },
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::ConflictSolver(doc) => {
            Some(conflict_solver::render_conflict_solver(app, doc, cx).into_any_element())
        }
        ActiveSpecialView::IndexEditor {
            path,
            head,
            index,
            worktree,
            doc,
            current_change_idx,
            overview_ruler,
        } => Some(
            index_editor::render_index_editor(
                app,
                index_editor::IndexEditorViewData {
                    path,
                    initial_index: index,
                    head_raw: head.unwrap_or_default(),
                    wt_raw: worktree.unwrap_or_default(),
                    doc,
                    current_change_idx,
                    overview_ruler,
                },
                window,
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::Blame {
            path,
            revision,
            lines,
            selected_line,
            tracked_files,
            file_commits,
        } => Some(
            blame::render_blame_view(
                app,
                path,
                revision,
                lines,
                selected_line,
                tracked_files,
                file_commits,
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::FileHistory {
            path,
            commits,
            selected_idx,
            selected_diffs,
        } => Some(
            file_history::render_file_history_view(
                app,
                path,
                commits,
                selected_idx,
                selected_diffs,
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::GrepSearch {
            query,
            case_insensitive,
            use_regex,
            matches,
        } => Some(
            grep_search::render_grep_search_view(
                app,
                query,
                case_insensitive,
                use_regex,
                matches,
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::InteractiveRebase {
            base_ref,
            items,
            selected_idx,
        } => Some(
            interactive_rebase::render_interactive_rebase_view(
                app,
                base_ref,
                items,
                selected_idx,
                cx,
            )
            .into_any_element(),
        ),
        ActiveSpecialView::Reflog {
            entries,
            selected_idx,
        } => Some(reflog::render_reflog_view(app, entries, selected_idx, cx).into_any_element()),
        ActiveSpecialView::CompareDiff {
            base_ref,
            target_ref,
            diffs,
            selected_file_idx,
        } => Some(
            compare::render_compare_view(app, base_ref, target_ref, diffs, selected_file_idx, cx)
                .into_any_element(),
        ),
        ActiveSpecialView::Investigate {
            query,
            entries,
            selected_idx,
            error,
        } => Some(
            investigate::render_investigate_view(app, query, entries, selected_idx, error, cx)
                .into_any_element(),
        ),
        ActiveSpecialView::ReviewBoard {
            target,
            state_filter,
            pull_requests,
            selected_number,
            detail,
            loading,
            error,
            creating_pr,
        } => Some(
            review_board::render_review_board_view(
                app,
                review_board::ReviewBoardViewArgs {
                    target,
                    state_filter,
                    pull_requests,
                    selected_number,
                    detail: detail.map(|d| *d),
                    loading,
                    error,
                    creating_pr,
                },
                cx,
            )
            .into_any_element(),
        ),
    }
}
