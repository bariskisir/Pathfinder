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

    pub(crate) fn compare_has_edits(&self, cx: &Context<Self>) -> bool {
        self.active_tab().is_some_and(|tab|matches!(&tab.special_view,ActiveSpecialView::FileCompare{editor_synced:true,right_content,..} if self.code_editor_input.read(cx).value().as_ref()!=right_content.as_str()))
    }

    pub(crate) fn guard_unsaved_compare(&mut self, reload: bool, cx: &mut Context<Self>) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        let ActiveSpecialView::FileCompare { editor_synced: true, path, right_content, .. } = &tab.special_view
        else {
            return false;
        };
        if self.code_editor_input.read(cx).value().as_ref() == right_content.as_str() {
            return false;
        }
        self.modal =
            crate::state::ActiveModal::UnsavedCompare { path: path.clone(), reload, origin: tab.session_id };
        self.activate_main_window(cx);
        cx.notify();
        true
    }

    pub(crate) fn discard_compare_edits(&mut self, cx: &mut Context<Self>) {
        let crate::state::ActiveModal::UnsavedCompare { path, reload, origin } = self.modal.clone() else {
            return;
        };
        self.modal = crate::state::ActiveModal::None;
        cx.notify();
        if let Some(tab) = self.active_tab_mut()
            && tab.session_id == origin
            && let ActiveSpecialView::FileCompare { path: cur, editor_synced, editing_right, .. } =
                &mut tab.special_view
            && *cur == path
        {
            *editor_synced = false;
            *editing_right = false;
            if reload {
                self.reload_file_compare_async(cx);
            } else {
                self.close_special_view(cx);
            }
        }
    }

    pub fn close_special_view(&mut self, cx: &mut Context<Self>) {
        if self.guard_unsaved_compare(false, cx) {
            return;
        }
        self.compare_gen = self.compare_gen.wrapping_add(1);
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
