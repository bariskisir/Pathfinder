mod common;

#[path = "advanced_git_tests/clone_paging.rs"]
mod clone_paging;
#[path = "advanced_git_tests/file_ops.rs"]
mod file_ops;
#[path = "advanced_git_tests/history_editing.rs"]
mod history_editing;
#[path = "advanced_git_tests/perf_watcher.rs"]
mod perf_watcher;
#[path = "advanced_git_tests/remotes_maintenance.rs"]
mod remotes_maintenance;
#[path = "advanced_git_tests/repo_features.rs"]
mod repo_features;

use pathfinder_git::GitRepository;
use tempfile::TempDir;

pub(crate) fn make_repo() -> (TempDir, GitRepository) {
    common::init_test_repo(false)
}
