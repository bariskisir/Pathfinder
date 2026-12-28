mod activate;
mod graph;
mod quick_find;
mod special;
mod views;

use crate::git::DirectoryNode;
use crate::state::{ActiveSpecialView, BranchListRow, FocusedPane, PathFinderApp};
use gpui_kit::{Context, ScrollStrategy, Window};
use std::collections::HashSet;
use std::path::PathBuf;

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
    pub fn move_selection(&mut self, delta: isize, window: &Window, cx: &mut Context<Self>) {
        if self.has_blocking_main_modal() || self.open_menu.is_some() || self.context_menu.is_some() {
            return;
        }
        let route_special = if self.detail_windows.enabled {
            self.is_special_view_window(window)
        } else {
            self.active_tab().is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
        };
        if route_special {
            self.move_selection_special_view(delta, cx);
            return;
        }

        match self.focused_pane {
            FocusedPane::Commit | FocusedPane::Output => {}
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
        let prev_cursor = self.file_selection_cursor.clone();
        let Some((root, files, _)) = self.active_filtered_files(cx) else {
            return;
        };
        let Some(next_path) = ({
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            if files.is_empty() {
                return;
            }
            let cur = prev_cursor
                .as_ref()
                .filter(|(r, _)| r == &root)
                .and_then(|(_, p)| files.iter().position(|f| &f.path == p))
                .or_else(|| tab.selected_files.last().and_then(|sel| files.iter().position(|f| &f.path == sel)));
            let next_idx = resolve_next_index(cur, files.len(), delta);
            tab.files_scroll_handle.scroll_to_item(next_idx, ScrollStrategy::Nearest);
            let candidate = files[next_idx].path.clone();
            if cur == Some(next_idx)
                && tab.selected_files.len() == 1
                && tab.selected_files.first().map(String::as_str) == Some(candidate.as_str())
            {
                None
            } else {
                Some(candidate)
            }
        }) else {
            cx.notify();
            return;
        };
        self.select_file(next_path, false, cx);
    }

    fn move_selection_branches(&mut self, delta: isize, cx: &mut Context<Self>) {
        let filter = self.branch_filter_input.read(cx).value().trim().to_lowercase();
        let include_head = self.perspective == crate::foundation::Perspective::LogGraph;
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
                BranchListRow::Worktree { .. }
                | BranchListRow::Head { .. }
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
            BranchListRow::Worktree { .. }
            | BranchListRow::Head { .. }
            | BranchListRow::SectionHeader { .. }
            | BranchListRow::Folder { .. } => false,
        });
        let target_sel_pos = resolve_next_index(cur_pos, selectable.len(), delta);
        let target_row_idx = selectable[target_sel_pos];
        tab.branches_scroll_handle.scroll_to_item(target_row_idx, ScrollStrategy::Nearest);
        if cur_pos == Some(target_sel_pos) {
            cx.notify();
            return;
        }
        match &rows[target_row_idx] {
            BranchListRow::LocalBranch { name, .. } | BranchListRow::RemoteBranch { name, .. } => {
                tab.selected_branch = Some(name.clone());
                tab.selected_tag = None;
            }
            BranchListRow::Tag { name, .. } => {
                tab.selected_tag = Some(name.clone());
                tab.selected_branch = None;
            }
            BranchListRow::Worktree { .. }
            | BranchListRow::Head { .. }
            | BranchListRow::SectionHeader { .. }
            | BranchListRow::Folder { .. } => {}
        }
        cx.notify();
    }

    fn move_selection_repositories(&mut self, delta: isize, cx: &mut Context<Self>) {
        let entries = self.visible_repo_list_entries();
        let len = entries.len();
        if len == 0 {
            return;
        }
        let cur = self
            .selected_repo_path
            .as_deref()
            .and_then(|p| entries.iter().position(|(path, _)| path.as_path() == p));
        let next_idx = resolve_next_index(cur, len, delta);
        let (path, dom_idx) = entries[next_idx].clone();
        views::scroll_list_handle_to_item(&self.repos_scroll, dom_idx);
        if cur == Some(next_idx) {
            cx.notify();
            return;
        }
        self.select_repo_bookmark(path, cx);
    }

    fn visible_repo_list_entries(&self) -> Vec<(PathBuf, usize)> {
        let repos = self.settings.ordered_repos();
        if repos.is_empty() {
            return Vec::new();
        }
        let active_root = self.active_tab().map(|t| t.repo.root().to_path_buf());
        let active_dir_rows = if self.active_repo_dirs_expanded {
            self.active_tab().map(|t| count_visible_dir_rows(&t.dir_tree, &t.expanded_dirs)).unwrap_or(0)
        } else {
            0
        };
        let groups = &self.settings.repo_groups;
        let mut out = Vec::with_capacity(repos.len());
        let mut dom_idx = 0usize;
        if groups.len() <= 1 {
            for repo in repos {
                let is_active = active_root.as_deref() == Some(repo.path.as_path());
                out.push((repo.path, dom_idx));
                dom_idx += 1;
                if is_active {
                    dom_idx += active_dir_rows;
                }
            }
        } else {
            for grp in groups {
                dom_idx += 1;
                if !grp.expanded {
                    continue;
                }
                for repo in
                    repos.iter().filter(|r| r.group.as_deref().unwrap_or("Repositories") == grp.name.as_str())
                {
                    let is_active = active_root.as_deref() == Some(repo.path.as_path());
                    out.push((repo.path.clone(), dom_idx));
                    dom_idx += 1;
                    if is_active {
                        dom_idx += active_dir_rows;
                    }
                }
            }
        }
        out
    }
}

fn count_visible_dir_rows(tree: &DirectoryNode, expanded: &HashSet<String>) -> usize {
    fn visit(node: &DirectoryNode, expanded: &HashSet<String>, count: &mut usize) {
        if *count >= 400 {
            return;
        }
        *count += 1;
        if !node.children.is_empty() && expanded.contains(&node.rel_path) {
            for child in &node.children {
                visit(child, expanded, count);
                if *count >= 400 {
                    return;
                }
            }
        }
    }
    let mut count = 0usize;
    for child in &tree.children {
        visit(child, expanded, &mut count);
        if count >= 400 {
            break;
        }
    }
    count.min(400)
}
