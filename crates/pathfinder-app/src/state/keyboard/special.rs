use super::resolve_next_index;
use super::views::scroll_handle_by_delta;
use crate::state::{ActiveSpecialView, DIFF_LINE_HEIGHT, PathFinderApp, SplitFocusArea};
use gpui_kit::{Context, ScrollStrategy, point, px};

impl PathFinderApp {
    /// Routes Up/Down/PageUp/PageDown/Home/End inside any active special view
    /// according to whether the user focused its list or code/diff pane.
    pub(super) fn move_selection_special_view(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(view) = self.active_tab().map(|t| t.special_view.clone()) else {
            return;
        };
        match view {
            ActiveSpecialView::None => {}
            ActiveSpecialView::IndexEditor { .. } => {
                if self.index_editor_editing_line.is_none() {
                    scroll_handle_by_delta(
                        self.index_editor_scroll_handle.base_handle(),
                        delta,
                        DIFF_LINE_HEIGHT,
                    );
                    cx.notify();
                }
            }
            ActiveSpecialView::FileCompare {
                editing_right: false,
                ..
            } => {
                scroll_handle_by_delta(
                    self.file_compare_scroll_handle.base_handle(),
                    delta,
                    DIFF_LINE_HEIGHT,
                );
                cx.notify();
            }
            ActiveSpecialView::FileCompare {
                editing_right: true,
                ..
            } => {}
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
            ActiveSpecialView::Blame {
                path,
                lines,
                selected_line,
                tracked_files,
                ..
            } => self.move_selection_blame(delta, &path, &lines, selected_line, &tracked_files, cx),
            ActiveSpecialView::FileHistory {
                commits,
                selected_idx,
                ..
            } => match self.special_view_focus {
                SplitFocusArea::List => {
                    if commits.is_empty() {
                        return;
                    }
                    let next = resolve_next_index(selected_idx, commits.len(), delta);
                    self.fh_list_scroll.scroll_to_item(next);
                    if let Some(tab) = self.active_tab() {
                        tab.commit_diff_scroll_handle
                            .base_handle()
                            .set_offset(point(px(0.0), px(0.0)));
                    }
                    self.select_file_history_commit(next, cx);
                }
                SplitFocusArea::Code => self.scroll_commit_diff(delta, cx),
            },
            ActiveSpecialView::CompareDiff {
                diffs,
                selected_file_idx,
                ..
            } => match self.special_view_focus {
                SplitFocusArea::List => {
                    if diffs.is_empty() {
                        return;
                    }
                    let next = resolve_next_index(
                        Some(selected_file_idx.min(diffs.len() - 1)),
                        diffs.len(),
                        delta,
                    );
                    if let Some(tab) = self.active_tab_mut() {
                        if let ActiveSpecialView::CompareDiff {
                            selected_file_idx: cur,
                            ..
                        } = &mut tab.special_view
                        {
                            *cur = next;
                        }
                        tab.commit_diff_scroll_handle
                            .base_handle()
                            .set_offset(point(px(0.0), px(0.0)));
                    }
                    self.cmp_files_scroll.scroll_to_item(next);
                    cx.notify();
                }
                SplitFocusArea::Code => self.scroll_commit_diff(delta, cx),
            },
            ActiveSpecialView::Reflog {
                entries,
                selected_idx,
            } => {
                if entries.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, entries.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::Reflog {
                        selected_idx: cur, ..
                    } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                self.reflog_scroll.scroll_to_item(next);
                cx.notify();
            }
            ActiveSpecialView::InteractiveRebase {
                items,
                selected_idx,
                ..
            } => {
                if items.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, items.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::InteractiveRebase {
                        selected_idx: cur, ..
                    } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                cx.notify();
            }
            ActiveSpecialView::GrepSearch { .. } => {}
            ActiveSpecialView::Investigate {
                entries,
                selected_idx,
                ..
            } => {
                if entries.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_idx, entries.len(), delta);
                self.fh_list_scroll.scroll_to_item(next);
                self.select_investigate_entry(next, cx);
            }
            ActiveSpecialView::ReviewBoard {
                pull_requests,
                selected_number,
                creating_pr: false,
                ..
            } => {
                if pull_requests.is_empty() {
                    return;
                }
                let cur_idx = selected_number
                    .and_then(|num| pull_requests.iter().position(|pr| pr.number == num));
                let next = resolve_next_index(cur_idx, pull_requests.len(), delta);
                if let Some(pr) = pull_requests.get(next) {
                    let num = pr.number;
                    self.fh_list_scroll.scroll_to_item(next);
                    self.select_review_pr(num, cx);
                }
            }
            ActiveSpecialView::ReviewBoard { .. } => {}
        }
    }

    fn move_selection_blame(
        &mut self,
        delta: isize,
        current_path: &str,
        lines: &[pathfinder_git::BlameLine],
        selected_line: Option<usize>,
        tracked_files: &[String],
        cx: &mut Context<Self>,
    ) {
        match self.special_view_focus {
            SplitFocusArea::List => {
                let filter = self
                    .blame_file_filter_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_lowercase();
                let files: Vec<&String> = tracked_files
                    .iter()
                    .filter(|f| filter.is_empty() || f.to_lowercase().contains(&filter))
                    .collect();
                if files.is_empty() {
                    return;
                }
                let cur = files.iter().position(|f| f.as_str() == current_path);
                let next = resolve_next_index(cur, files.len(), delta);
                self.blame_files_scroll_handle
                    .scroll_to_item(next, ScrollStrategy::Nearest);
                let target = files[next].clone();
                self.open_blame(Some(target), None, cx);
            }
            SplitFocusArea::Code => {
                if lines.is_empty() {
                    return;
                }
                let next = resolve_next_index(selected_line, lines.len(), delta);
                if let Some(tab) = self.active_tab_mut()
                    && let ActiveSpecialView::Blame {
                        selected_line: cur, ..
                    } = &mut tab.special_view
                {
                    *cur = Some(next);
                }
                self.blame_lines_scroll_handle
                    .scroll_to_item(next, ScrollStrategy::Nearest);
                cx.notify();
            }
        }
    }
}
