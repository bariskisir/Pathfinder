use super::resolve_next_index;
use super::views::{scroll_handle_by_delta, scroll_list_handle_to_item};
use crate::state::{ActiveSpecialView, DIFF_LINE_HEIGHT, PathFinderApp, ReviewDetailTab, SplitFocusArea};
use gpui_kit::{Context, ScrollStrategy, point, px};

impl PathFinderApp {
    pub(super) fn move_selection_special_view(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(view) = self.active_tab().map(|t| t.special_view.clone()) else {
            return;
        };
        match view {
            ActiveSpecialView::None => {}
            ActiveSpecialView::IndexEditor { .. } => {
                if self.index_editor_editing_line.is_none() {
                    scroll_handle_by_delta(self.index_editor_scroll_handle.base_handle(), delta, DIFF_LINE_HEIGHT);
                    cx.notify();
                }
            }
            ActiveSpecialView::FileCompare { editing_right: false, .. } => {
                scroll_handle_by_delta(self.file_compare_scroll_handle.base_handle(), delta, DIFF_LINE_HEIGHT);
                cx.notify();
            }
            ActiveSpecialView::FileCompare { editing_right: true, .. } => {}
            ActiveSpecialView::ConflictSolver(_) => {
                if !self.conflict_manual_edit {
                    scroll_handle_by_delta(
                        self.conflict_solver_scroll_handle.base_handle(),
                        delta,
                        DIFF_LINE_HEIGHT,
                    );
                    cx.notify();
                }
            }
            ActiveSpecialView::Blame { path, lines, selected_line, tracked_files, .. } => {
                self.move_selection_blame(delta, &path, &lines, selected_line, &tracked_files, cx)
            }
            ActiveSpecialView::FileHistory { commits, selected_idx, .. } => match self.special_view_focus {
                SplitFocusArea::List => {
                    if commits.is_empty() {
                        return;
                    }
                    let next = resolve_next_index(selected_idx, commits.len(), delta);
                    scroll_list_handle_to_item(&self.fh_list_scroll, next);
                    if selected_idx == Some(next) {
                        cx.notify();
                        return;
                    }
                    if let Some(tab) = self.active_tab() {
                        tab.commit_diff_scroll_handle.base_handle().set_offset(point(px(0.0), px(0.0)));
                    }
                    self.select_file_history_commit(next, cx);
                }
                SplitFocusArea::Code => self.scroll_commit_diff(delta, cx),
            },
            ActiveSpecialView::CompareDiff { diffs, selected_file_idx, .. } => match self.special_view_focus {
                SplitFocusArea::List => {
                    if diffs.is_empty() {
                        return;
                    }
                    let next =
                        resolve_next_index(Some(selected_file_idx.min(diffs.len() - 1)), diffs.len(), delta);
                    self.cmp_files_scroll.scroll_to_item(next, ScrollStrategy::Nearest);
                    if next == selected_file_idx {
                        cx.notify();
                        return;
                    }
                    if let Some(tab) = self.active_tab_mut() {
                        if let ActiveSpecialView::CompareDiff { selected_file_idx: cur, .. } =
                            &mut tab.special_view
                        {
                            *cur = next;
                        }
                        tab.commit_diff_scroll_handle.base_handle().set_offset(point(px(0.0), px(0.0)));
                    }
                    cx.notify();
                }
                SplitFocusArea::Code => self.scroll_commit_diff(delta, cx),
            },
            ActiveSpecialView::Reflog { entries, selected_idx } => {
                if entries.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, entries.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::Reflog { selected_idx: cur, .. } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                scroll_list_handle_to_item(&self.reflog_scroll, next);
                cx.notify();
            }
            ActiveSpecialView::InteractiveRebase { items, selected_idx, .. } => {
                if items.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, items.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::InteractiveRebase { selected_idx: cur, .. } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                scroll_list_handle_to_item(&self.interactive_rebase_scroll, next);
                cx.notify();
            }
            ActiveSpecialView::GrepSearch { matches, selected_idx, .. } => {
                if matches.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, matches.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::GrepSearch { selected_idx: cur, .. } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                scroll_list_handle_to_item(&self.grep_scroll, next);
                cx.notify();
            }
            ActiveSpecialView::Investigate { entries, selected_idx, .. } => match self.special_view_focus {
                SplitFocusArea::List => {
                    if entries.is_empty() {
                        return;
                    }
                    let next = resolve_next_index(selected_idx, entries.len(), delta);
                    scroll_list_handle_to_item(&self.fh_list_scroll, next);
                    if selected_idx == Some(next) {
                        cx.notify();
                        return;
                    }
                    self.error_dialog_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                    self.select_investigate_entry(next, cx);
                }
                SplitFocusArea::Code => {
                    scroll_handle_by_delta(&self.error_dialog_scroll_handle, delta, DIFF_LINE_HEIGHT);
                    cx.notify();
                }
            },
            ActiveSpecialView::ReviewBoard(state) => self.move_selection_review_board(delta, &state, cx),
        }
    }

    fn move_selection_review_board(
        &mut self,
        delta: isize,
        state: &crate::state::ReviewBoardState,
        cx: &mut Context<Self>,
    ) {
        if state.detail_tab == ReviewDetailTab::Files
            && self.special_view_focus == SplitFocusArea::Code
            && let Some(detail) = &state.detail
            && !detail.files.is_empty()
        {
            let len = detail.files.len();
            let cur = state.selected_file_idx.min(len - 1);
            let next = resolve_next_index(Some(cur), len, delta);
            self.review_ui.files_scroll.scroll_to_item(next, ScrollStrategy::Nearest);
            if next == cur {
                cx.notify();
                return;
            }
            if let Some(tab) = self.active_tab_mut()
                && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
            {
                st.selected_file_idx = next;
                st.inline_draft = None;
            }
            self.review_ui.diff_vlist_scroll.base_handle().set_offset(point(px(0.0), px(0.0)));
            cx.notify();
            return;
        }
        let query = self.review_ui.search_input.read(cx).value().trim().to_ascii_lowercase();
        let visible: Vec<u64> = state
            .pull_requests
            .iter()
            .filter(|pr| {
                query.is_empty()
                    || pr.title.to_ascii_lowercase().contains(&query)
                    || pr.author.to_ascii_lowercase().contains(&query)
                    || pr.source_branch.to_ascii_lowercase().contains(&query)
                    || format!("#{}", pr.number).contains(&query)
            })
            .map(|pr| pr.number)
            .collect();
        if visible.is_empty() {
            return;
        }
        let cur = state.selected_number.and_then(|n| visible.iter().position(|p| *p == n));
        let next = resolve_next_index(cur, visible.len(), delta);
        scroll_list_handle_to_item(&self.review_ui.list_scroll, next);
        if cur == Some(next) {
            cx.notify();
            return;
        }
        let num = visible[next];
        self.select_review_pull_request(num, cx);
    }

    fn move_selection_blame(
        &mut self,
        delta: isize,
        current_path: &str,
        lines: &[crate::git::BlameLine],
        selected_line: Option<usize>,
        tracked_files: &[String],
        cx: &mut Context<Self>,
    ) {
        match self.special_view_focus {
            SplitFocusArea::List => {
                let filter = self.blame_file_filter_input.read(cx).value().trim().to_lowercase();
                let files: Vec<&String> = tracked_files
                    .iter()
                    .filter(|f| filter.is_empty() || f.to_lowercase().contains(&filter))
                    .collect();
                if files.is_empty() {
                    return;
                }
                let cur = files.iter().position(|f| f.as_str() == current_path);
                let next = resolve_next_index(cur, files.len(), delta);
                self.blame_files_scroll_handle.scroll_to_item(next, ScrollStrategy::Nearest);
                if cur == Some(next) {
                    cx.notify();
                    return;
                }
                let target = files[next].clone();
                self.open_blame(Some(target), None, cx);
            }
            SplitFocusArea::Code => {
                if lines.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_line, lines.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::Blame { selected_line: cur, .. } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                self.blame_lines_scroll_handle.scroll_to_item(next, ScrollStrategy::Nearest);
                cx.notify();
            }
        }
    }
}
