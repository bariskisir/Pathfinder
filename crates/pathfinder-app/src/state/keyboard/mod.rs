mod activate;
mod graph;
mod special;
mod views;

use crate::state::{ActiveSpecialView, BranchListRow, FocusedPane, PathFinderApp};
use gpui_kit::{Context, ScrollStrategy, Window};

pub(super) fn resolve_next_index(cur: Option<usize>, len: usize, delta: isize) -> usize {
    match cur {
        Some(pos) => (pos as i64 + delta as i64).clamp(0, (len - 1) as i64) as usize,
        None => {
            if delta == isize::MIN / 4 {
                0
            } else if delta == isize::MAX / 4 || delta < 0 {
                len - 1
            } else {
                0
            }
        }
    }
}

impl PathFinderApp {
    /// Moves the selection in the currently focused list/graph pane by `delta` rows,
    /// scrolling the active virtual list into view and loading diff/commit details asynchronously.
    pub fn move_selection(&mut self, delta: isize, window: &Window, cx: &mut Context<Self>) {
        if self.has_blocking_main_modal() || self.open_menu.is_some() || self.context_menu.is_some()
        {
            return;
        }
        let route_special = if self.detail_windows.enabled {
            self.is_special_view_window(window)
        } else {
            self.active_tab()
                .is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
        };
        if route_special {
            self.move_selection_special_view(delta, cx);
            return;
        }

        match self.focused_pane {
            FocusedPane::Files => self.move_selection_files(delta, cx),
            FocusedPane::Branches => self.move_selection_branches(delta, cx),
            FocusedPane::LogGraph => self.move_selection_log_graph(delta, cx),
            FocusedPane::WorkflowGraph => self.move_selection_workflow_graph(delta, cx),
            FocusedPane::Journal => self.move_selection_journal(delta, cx),
            FocusedPane::Repositories => self.move_selection_repositories(delta, cx),
            FocusedPane::Changes => self.scroll_active_diff(delta, cx),
            FocusedPane::CommitFiles => self.move_selection_commit_files(delta, cx),
            FocusedPane::CommitDiff => self.scroll_commit_diff(delta, cx),
        }
    }

    fn move_selection_files(&mut self, delta: isize, cx: &mut Context<Self>) {
        let search = self.file_filter_input.read(cx).value().to_string();
        let filters = self.settings.file_filters.clone();
        let prev_cursor = self.file_selection_cursor.clone();
        let next_path = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let root = tab.repo.root().to_path_buf();
            let (files, _) = tab.get_filtered_files(&filters, &search);
            if files.is_empty() {
                return;
            }
            let cur = prev_cursor
                .as_ref()
                .filter(|(r, _)| r == &root)
                .and_then(|(_, p)| files.iter().position(|f| &f.path == p))
                .or_else(|| {
                    tab.selected_files
                        .last()
                        .and_then(|sel| files.iter().position(|f| &f.path == sel))
                });
            let next_idx = resolve_next_index(cur, files.len(), delta);
            tab.files_scroll_handle
                .scroll_to_item(next_idx, ScrollStrategy::Nearest);
            files[next_idx].path.clone()
        };
        self.select_file(next_path, false, cx);
    }

    fn move_selection_branches(&mut self, delta: isize, cx: &mut Context<Self>) {
        let filter = self
            .branch_filter_input
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let include_head = self.perspective == pathfinder_core::Perspective::LogGraph;
        let cat = self.catalog.clone();
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let (rows, _, _) = tab.get_filtered_branches(&filter, include_head, &cat);
        let selectable: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| match row {
                BranchListRow::LocalBranch { .. }
                | BranchListRow::RemoteBranch { .. }
                | BranchListRow::Tag { .. } => Some(i),
                BranchListRow::Head { .. }
                | BranchListRow::SectionHeader { .. }
                | BranchListRow::Folder { .. } => None,
            })
            .collect();
        if selectable.is_empty() {
            return;
        }
        let cur_pos = selectable.iter().position(|&idx| match &rows[idx] {
            BranchListRow::LocalBranch { name, .. } | BranchListRow::RemoteBranch { name, .. } => {
                tab.selected_branch.as_deref() == Some(name.as_str())
            }
            BranchListRow::Tag { name, .. } => tab.selected_tag.as_deref() == Some(name.as_str()),
            BranchListRow::Head { .. }
            | BranchListRow::SectionHeader { .. }
            | BranchListRow::Folder { .. } => false,
        });
        let target_sel_pos = resolve_next_index(cur_pos, selectable.len(), delta);
        let target_row_idx = selectable[target_sel_pos];
        match &rows[target_row_idx] {
            BranchListRow::LocalBranch { name, .. } | BranchListRow::RemoteBranch { name, .. } => {
                tab.selected_branch = Some(name.clone());
                tab.selected_tag = None;
            }
            BranchListRow::Tag { name, .. } => {
                tab.selected_tag = Some(name.clone());
                tab.selected_branch = None;
            }
            BranchListRow::Head { .. }
            | BranchListRow::SectionHeader { .. }
            | BranchListRow::Folder { .. } => {}
        }
        tab.branches_scroll_handle
            .scroll_to_item(target_row_idx, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn move_selection_repositories(&mut self, delta: isize, cx: &mut Context<Self>) {
        let ordered = self.settings.ordered_repos();
        let len = ordered.len();
        if len == 0 {
            return;
        }
        let cur = self
            .selected_repo_path
            .as_deref()
            .and_then(|p| ordered.iter().position(|r| r.path == p));
        let next_idx = resolve_next_index(cur, len, delta);
        self.repos_scroll.scroll_to_item(next_idx);
        let path = ordered[next_idx].path.clone();
        self.select_repo_bookmark(path, cx);
    }
}
