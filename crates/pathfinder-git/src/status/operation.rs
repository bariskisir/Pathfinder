use super::snapshot::RepoOperationState;
use std::fs;
use std::path::Path;

/// Detects active merge / rebase / cherry-pick / revert / bisect state from `.git`.
pub fn detect_operation_state(git_dir: &Path) -> RepoOperationState {
    let rebase_merge = git_dir.join("rebase-merge");
    if rebase_merge.is_dir() {
        let current = read_usize_file(&rebase_merge.join("msgnum"));
        let total = read_usize_file(&rebase_merge.join("end"));
        let interactive = rebase_merge.join("interactive").exists();
        return RepoOperationState::Rebasing {
            current,
            total,
            interactive,
        };
    }

    let rebase_apply = git_dir.join("rebase-apply");
    if rebase_apply.is_dir() {
        let current = read_usize_file(&rebase_apply.join("next"));
        let total = read_usize_file(&rebase_apply.join("last"));
        return RepoOperationState::Rebasing {
            current,
            total,
            interactive: false,
        };
    }

    if git_dir.join("MERGE_HEAD").exists() {
        return RepoOperationState::Merging;
    }
    if git_dir.join("CHERRY_PICK_HEAD").exists() {
        return RepoOperationState::CherryPicking;
    }
    if git_dir.join("REVERT_HEAD").exists() {
        return RepoOperationState::Reverting;
    }
    if git_dir.join("BISECT_LOG").exists() {
        return RepoOperationState::Bisecting;
    }

    RepoOperationState::Normal
}

fn read_usize_file(path: &Path) -> Option<usize> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}
