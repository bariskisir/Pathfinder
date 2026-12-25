use crate::git::WorktreeInfo;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

const MIN_SIBLINGS_FOR_FOLDER: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AgentWorktreeRow {
    Folder { key: String, label: String, depth: usize, expanded: bool, descendants: Vec<PathBuf> },
    Worktree { index: usize, label: String, depth: usize, path: PathBuf },
}

pub(crate) fn linked_worktrees(trees: &[WorktreeInfo]) -> impl Iterator<Item = &WorktreeInfo> {
    trees.iter().skip(1).filter(|tree| !tree.is_bare && !tree.is_prunable)
}

pub(crate) fn worktree_label(tree: &WorktreeInfo) -> String {
    tree.branch
        .as_deref()
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| tree.path.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

pub(crate) fn build_agent_worktree_rows(
    trees: &[WorktreeInfo],
    collapsed_folders: &HashSet<String>,
) -> Vec<AgentWorktreeRow> {
    let items: Vec<(String, PathBuf)> =
        linked_worktrees(trees).map(|tree| (worktree_label(tree), tree.path.clone())).collect();
    let mut rows = Vec::new();
    let mut next_index = 0usize;
    build_worktree_level("", 0, items, collapsed_folders, &mut next_index, &mut rows);
    rows
}

pub(crate) fn collect_worktree_folder_keys(trees: &[WorktreeInfo]) -> HashSet<String> {
    build_agent_worktree_rows(trees, &HashSet::new())
        .into_iter()
        .filter_map(|row| match row {
            AgentWorktreeRow::Folder { key, .. } => Some(key),
            AgentWorktreeRow::Worktree { .. } => None,
        })
        .collect()
}

fn build_worktree_level(
    folder_path: &str,
    depth: usize,
    items: Vec<(String, PathBuf)>,
    collapsed_folders: &HashSet<String>,
    next_index: &mut usize,
    out: &mut Vec<AgentWorktreeRow>,
) {
    let mut groups: BTreeMap<String, Vec<(String, PathBuf)>> = BTreeMap::new();
    let mut leaves: Vec<(String, PathBuf)> = Vec::new();

    for (label, path) in items {
        if let Some((seg, rest)) = label.split_once('/')
            && !seg.is_empty()
            && !rest.is_empty()
        {
            groups.entry(seg.to_string()).or_default().push((rest.to_string(), path));
        } else {
            leaves.push((label, path));
        }
    }

    let mut folders: Vec<(String, Vec<(String, PathBuf)>)> = Vec::new();
    for (seg, mut children) in groups {
        if children.len() >= MIN_SIBLINGS_FOR_FOLDER {
            folders.push((seg, children));
        } else if let Some((only_rest, path)) = children.pop() {
            leaves.push((format!("{seg}/{only_rest}"), path));
        }
    }

    folders.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0)));

    for (seg, children) in folders {
        let key = if folder_path.is_empty() { seg.clone() } else { format!("{folder_path}/{seg}") };
        let expanded = !collapsed_folders.contains(&key);
        let descendants = children.iter().map(|(_, path)| path.clone()).collect();
        out.push(AgentWorktreeRow::Folder { key: key.clone(), label: seg, depth, expanded, descendants });
        if expanded {
            build_worktree_level(&key, depth + 1, children, collapsed_folders, next_index, out);
        }
    }

    leaves.sort_by(|a, b| {
        a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0)).then_with(|| a.1.cmp(&b.1))
    });
    for (label, path) in leaves {
        let index = *next_index;
        *next_index += 1;
        out.push(AgentWorktreeRow::Worktree { index, label, depth, path });
    }
}
