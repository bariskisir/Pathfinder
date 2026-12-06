mod blame;
mod commit_diff_nav;
mod conflict_actions;
mod conflict_solver;
mod file_compare;
mod file_compare_actions;
mod file_compare_block_actions;
mod file_compare_commit;
mod file_compare_edit;
mod file_compare_inline;
mod file_compare_inline_keys;
mod file_compare_nav;
mod file_compare_reload;
mod file_history;
mod grep_search;
mod index_editor;
mod interactive_rebase;
mod managers_lfs_notes;
mod managers_repo;
mod reflog_compare;

use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::overview_ruler::OverviewRulerModel;
use gpui_kit::{Context, Window};
use std::rc::Rc;

impl PathFinderApp {
    pub fn toggle_blame_view(&mut self, cx: &mut Context<Self>) {
        if self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::Blame { .. }))
        {
            self.close_special_view(cx);
        } else {
            self.open_blame(None, None, cx);
        }
    }

    pub fn toggle_conflict_solver_view(&mut self, cx: &mut Context<Self>) {
        if self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::ConflictSolver(_)))
        {
            self.close_special_view(cx);
        } else {
            self.open_conflict_solver(None, cx);
        }
    }

    pub fn toggle_index_editor_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::IndexEditor { .. }))
        {
            self.close_special_view(cx);
        } else {
            self.open_index_editor(window, cx);
        }
    }

    pub fn close_special_view(&mut self, cx: &mut Context<Self>) {
        self.hovered_gutter_block = None;
        self.file_compare_editing_line = None;
        self.conflict_overview_ruler = Rc::new(OverviewRulerModel::default());
        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::None;
        }
        if let Some((hash, selected_file_idx)) = self.return_commit_inspector.take() {
            self.modal = crate::state::ActiveModal::CommitInspector {
                hash,
                selected_file_idx,
            };
        }
        cx.notify();
    }
}
