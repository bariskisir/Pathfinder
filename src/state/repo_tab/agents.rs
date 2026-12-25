use super::RepoTabState;
use super::agents_tree::{collect_worktree_folder_keys, linked_worktrees, worktree_label};
use crate::foundation::Perspective;
use crate::git::{GitRepository, GitResult, LogQuery, WorktreeInfo, WorktreeStatusSummary};
use crate::state::PathFinderApp;
use gpui_kit::{Context, ScrollStrategy};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub(crate) fn load_worktree_filter(
    repo: &GitRepository,
    checked: Option<&HashSet<PathBuf>>,
    query: &mut LogQuery,
) -> GitResult<Vec<WorktreeInfo>> {
    query.all_refs = false;
    query.branch_or_ref = None;
    query.extra_refs.clear();
    let trees = repo.list_worktrees()?;
    query.extra_refs = linked_worktrees(&trees)
        .filter(|tree| checked.is_none_or(|paths| paths.contains(&tree.path)))
        .filter_map(|tree| tree.head_hash.clone())
        .filter(|hash| !hash.bytes().all(|byte| byte == b'0'))
        .collect();
    Ok(trees)
}

pub(crate) fn load_worktree_summaries(
    repo: &GitRepository,
    trees: &[WorktreeInfo],
) -> HashMap<PathBuf, WorktreeStatusSummary> {
    let base_ref = trees.first().and_then(|t| t.head_hash.as_deref()).unwrap_or("");
    let targets: Vec<PathBuf> = linked_worktrees(trees).map(|t| t.path.clone()).collect();
    if targets.is_empty() {
        return HashMap::new();
    }
    std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(targets.len());
        for path in targets {
            handles.push(s.spawn(move || {
                let summary = repo.worktree_status_summary(&path, base_ref);
                (path, summary)
            }));
        }
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

impl RepoTabState {
    pub(super) fn append_worktree_rows(
        &self,
        rows: &mut Vec<super::BranchListRow>,
        filter: &str,
        cat: &crate::foundation::Catalog,
    ) {
        use super::branch_tree::{TreeInput, append_slash_tree_rows};
        use super::{BranchListRow, BranchSectionKind};

        let items: Vec<TreeInput<(String, String)>> = linked_worktrees(&self.worktrees)
            .filter_map(|tree| {
                let name = worktree_label(tree);
                let revision =
                    tree.branch.as_ref().map(|b| format!("refs/heads/{b}")).or_else(|| tree.head_hash.clone())?;
                (name.to_lowercase().contains(filter) || revision.to_lowercase().contains(filter))
                    .then_some(TreeInput { path: name.clone(), payload: (name, revision) })
            })
            .collect();
        if items.is_empty() {
            return;
        }
        let expanded = self.worktrees_expanded || !filter.is_empty();
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Worktrees,
            label: cat.t("agents.worktrees").into(),
            subtitle: None,
            count: items.len(),
            expanded,
        });
        if expanded {
            append_slash_tree_rows(
                "worktrees",
                items,
                &self.branches_expanded_folders,
                !filter.is_empty(),
                rows,
                &|leaves| {
                    leaves.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0)));
                },
                &|display_name, depth, (name, revision)| BranchListRow::Worktree {
                    name,
                    display_name,
                    depth,
                    revision,
                },
            );
        }
    }

    pub(crate) fn apply_worktree_list(&mut self, trees: Vec<WorktreeInfo>) {
        if let Some(checked) = &mut self.checked_worktrees {
            checked.retain(|path| linked_worktrees(&trees).any(|tree| tree.path == *path));
        }
        let valid_folders = collect_worktree_folder_keys(&trees);
        self.collapsed_worktree_folders.retain(|key| valid_folders.contains(key));
        self.worktree_summaries.retain(|path, _| linked_worktrees(&trees).any(|tree| tree.path == *path));
        self.filtered_branches_cache = None;
        self.worktrees = trees;
    }

    pub(crate) fn clear_commit_selection(&mut self) {
        self.selected_commit_hash = None;
        self.selected_commit_hashes.clear();
        self.loading_commit_hash = None;
        self.commit_selection_anchor = None;
        self.selected_commit_files = Default::default();
        self.selected_commit_diffs = Default::default();
        self.selected_commit_sig = None;
        self.selected_commit_note = None;
        self.selected_commit_overview_ruler = Default::default();
        self.selected_commit_file_idx = 0;
    }
}

impl PathFinderApp {
    pub(crate) fn set_all_agent_worktrees(&mut self, checked: bool, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.checked_worktrees = (!checked).then(HashSet::new);
            self.load_log_page_async(0, cx);
        }
    }

    pub(crate) fn set_agent_worktrees(&mut self, paths: &[PathBuf], checked: bool, cx: &mut Context<Self>) {
        if self.perspective != Perspective::Agents {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let all_paths: HashSet<PathBuf> = linked_worktrees(&tab.worktrees).map(|tree| tree.path.clone()).collect();
        let selected = tab.checked_worktrees.get_or_insert_with(|| all_paths.clone());
        for path in paths {
            if checked {
                if all_paths.contains(path) {
                    selected.insert(path.clone());
                }
            } else {
                selected.remove(path);
            }
        }
        if selected.len() == all_paths.len() {
            tab.checked_worktrees = None;
        }
        self.load_log_page_async(0, cx);
    }

    pub(crate) fn isolate_agent_worktrees(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        if self.perspective != Perspective::Agents {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let all_paths: HashSet<PathBuf> = linked_worktrees(&tab.worktrees).map(|tree| tree.path.clone()).collect();
        let next: HashSet<PathBuf> = paths.iter().filter(|p| all_paths.contains(*p)).cloned().collect();
        tab.checked_worktrees = if next.len() == all_paths.len() { None } else { Some(next) };
        self.load_log_page_async(0, cx);
    }

    pub(crate) fn toggle_agent_worktree(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.perspective != Perspective::Agents {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let all_paths: HashSet<PathBuf> = linked_worktrees(&tab.worktrees).map(|tree| tree.path.clone()).collect();
        if !all_paths.contains(path) {
            return;
        }
        let selected = tab.checked_worktrees.get_or_insert_with(|| all_paths.clone());
        if !selected.remove(path) {
            selected.insert(path.to_path_buf());
        }
        if selected.len() == all_paths.len() {
            tab.checked_worktrees = None;
        }
        self.load_log_page_async(0, cx);
    }

    pub(crate) fn focus_agent_worktree_head(&mut self, path: &Path, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(head_hash) = linked_worktrees(&tab.worktrees)
            .find(|tree| tree.path == path)
            .and_then(|tree| tree.head_hash.as_deref())
            .filter(|hash| !hash.bytes().all(|byte| byte == b'0'))
            .map(str::to_string)
        else {
            return;
        };
        let Some(row_idx) = tab.log_graph.iter().position(|row| row.commit.hash == head_hash) else {
            return;
        };
        tab.log_scroll_handle.scroll_to_item(row_idx, ScrollStrategy::Center);
        self.select_commit_async(head_hash, cx);
    }

    pub(crate) fn toggle_agent_worktree_folder(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if !tab.collapsed_worktree_folders.remove(key) {
            tab.collapsed_worktree_folders.insert(key.to_string());
        }
        cx.notify();
    }

    pub(crate) fn set_all_agent_worktree_folders_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if expanded {
            tab.collapsed_worktree_folders.clear();
        } else {
            tab.collapsed_worktree_folders = collect_worktree_folder_keys(&tab.worktrees);
        }
        cx.notify();
    }

    pub(crate) fn set_agent_worktree_locked(&mut self, path: PathBuf, locked: bool, cx: &mut Context<Self>) {
        let (busy, ok) = if locked {
            (self.t("busy.loading_worktrees").to_string(), self.t("toast.locked_worktree").to_string())
        } else {
            (self.t("busy.loading_worktrees").to_string(), self.t("toast.unlocked_worktree").to_string())
        };
        self.run_async_git_op(
            busy,
            ok,
            move |repo| if locked { repo.lock_worktree(&path, None) } else { repo.unlock_worktree(&path) },
            cx,
        );
    }

    pub(crate) fn remove_agent_worktree(&mut self, path: PathBuf, force: bool, cx: &mut Context<Self>) {
        let busy = self.t("busy.removing_worktree").to_string();
        let ok = self.t("toast.removed_worktree").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.remove_worktree(&path, force), cx);
    }
}
