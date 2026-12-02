pub mod blame;
mod common;
mod compare;
pub(crate) mod conflict_solver;
pub(crate) mod file_compare;
mod file_history;
mod grep_search;
mod index_editor;
mod interactive_rebase;
mod log_graph;
pub mod overview_ruler;
mod reflog;
mod styled_code;
mod workflow;

pub(crate) use common::{
    display_char_len, pill_btn, special_header, toggle_pill_btn, truncate_header_path,
    wrapped_line_height,
};
pub use log_graph::render_log_graph_perspective;
pub(crate) use styled_code::render_styled_code_text;
pub use workflow::render_workflow_perspective;

use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::{Context, IntoElement, Window};

/// Dispatches any active specialized tool view (File Compare, Conflict Solver, Index Editor,
/// Blame, File History, Grep Search, Interactive Rebase, Reflog, Compare Refs).
pub fn render_special_view(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<gpui_kit::AnyElement> {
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
            index: _,
            worktree,
        } => Some(
            index_editor::render_index_editor(app, path, head, worktree, cx).into_any_element(),
        ),
        ActiveSpecialView::Blame {
            path,
            revision,
            lines,
            selected_line,
            tracked_files,
        } => Some(
            blame::render_blame_view(app, path, revision, lines, selected_line, tracked_files, cx)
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
    }
}
