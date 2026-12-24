use super::RepoTabState;
use crate::foundation::Perspective;
use crate::git::{GitRepository, GitResult, LogQuery, WorktreeInfo};
use crate::state::PathFinderApp;
use gpui_kit::Context;
use std::collections::HashSet;
use std::path::PathBuf;

pub(crate) fn linked_worktrees(trees: &[WorktreeInfo]) -> impl Iterator<Item = &WorktreeInfo> {
    trees.iter().skip(1).filter(|tree| !tree.is_bare && !tree.is_prunable)
}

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

impl RepoTabState {
    pub(super) fn append_worktree_rows(
        &self,
        rows: &mut Vec<super::BranchListRow>,
        filter: &str,
        cat: &crate::foundation::Catalog,
    ) {
        use super::{BranchListRow, BranchSectionKind};
        let entries = linked_worktrees(&self.worktrees)
            .filter_map(|tree| {
                let name = tree.path.file_name()?.to_string_lossy().into_owned();
                let revision = tree
                    .branch
                    .as_ref()
                    .map(|name| format!("refs/heads/{name}"))
                    .or_else(|| tree.head_hash.clone())?;
                (name.to_lowercase().contains(filter) || revision.to_lowercase().contains(filter))
                    .then_some(BranchListRow::Worktree { name, revision })
            })
            .collect::<Vec<_>>();
        if entries.is_empty() {
            return;
        }
        let expanded = self.worktrees_expanded || !filter.is_empty();
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Worktrees,
            label: cat.t("agents.worktrees").into(),
            subtitle: None,
            count: entries.len(),
            expanded,
        });
        if expanded {
            rows.extend(entries);
        }
    }

    pub(crate) fn apply_worktree_list(&mut self, trees: Vec<WorktreeInfo>) {
        if let Some(checked) = &mut self.checked_worktrees {
            checked.retain(|path| linked_worktrees(&trees).any(|tree| tree.path == *path));
        }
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
    pub(crate) fn toggle_agent_worktree(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        if self.perspective != Perspective::Agents {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if !linked_worktrees(&tab.worktrees).any(|tree| tree.path == path) {
            return;
        }
        let selected = tab
            .checked_worktrees
            .get_or_insert_with(|| linked_worktrees(&tab.worktrees).map(|tree| tree.path.clone()).collect());
        if !selected.remove(path) {
            selected.insert(path.to_path_buf());
        }
        self.load_log_page_async(0, cx);
    }
}
