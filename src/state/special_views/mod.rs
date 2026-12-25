#[path = "history/blame.rs"]
mod blame;
mod commit_diff_nav;
mod conflict_actions;
mod conflict_solver;
mod file_compare;
#[path = "history/file_history.rs"]
mod file_history;
#[path = "history/grep_search.rs"]
mod grep_search;
mod index_editor;
mod interactive_rebase;
#[path = "history/investigate.rs"]
mod investigate;
mod managers_lfs_notes;
mod managers_repo;
#[path = "history/reflog_compare.rs"]
mod reflog_compare;
#[path = "reviews/review_actions.rs"]
mod review_actions;
#[path = "reviews/review_board.rs"]
mod review_board;
#[path = "reviews/review_checkout.rs"]
mod review_checkout;
#[path = "reviews/review_configure.rs"]
mod review_configure;
#[path = "reviews/review_lifecycle.rs"]
mod review_lifecycle;
#[path = "reviews/review_oauth.rs"]
mod review_oauth;
#[path = "reviews/review_queries.rs"]
mod review_queries;

use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::overview_ruler::OverviewRulerModel;
use gpui_kit::{Context, Window};
use std::rc::Rc;

impl PathFinderApp {
    pub fn toggle_blame_view(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_some_and(|t| matches!(t.special_view, ActiveSpecialView::Blame { .. })) {
            self.close_special_view(cx);
        } else {
            self.open_blame(None, None, cx);
        }
    }

    pub fn toggle_conflict_solver_view(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_some_and(|t| matches!(t.special_view, ActiveSpecialView::ConflictSolver(_))) {
            self.close_special_view(cx);
        } else {
            self.open_conflict_solver(None, cx);
        }
    }

    pub fn toggle_index_editor_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_tab().is_some_and(|t| matches!(t.special_view, ActiveSpecialView::IndexEditor { .. })) {
            self.close_special_view(cx);
        } else {
            self.open_index_editor(window, cx);
        }
    }

    pub fn close_special_view(&mut self, cx: &mut Context<Self>) {
        self.hovered_gutter_block = None;
        self.file_compare_editing_line = None;
        self.index_editor_editing_line = None;
        self.pending_index_editor_scroll = None;
        self.conflict_overview_ruler = Rc::new(OverviewRulerModel::default());
        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::None;
        }
        if let Some((hash, selected_file_idx)) = self.return_commit_inspector.take() {
            self.modal = crate::state::ActiveModal::CommitInspector { hash, selected_file_idx };
        }
        cx.notify();
    }
}
