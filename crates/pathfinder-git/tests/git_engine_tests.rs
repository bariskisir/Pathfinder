mod common;

#[path = "git_engine_tests/branches_remotes.rs"]
mod branches_remotes;
#[path = "git_engine_tests/conflicts_and_parsing.rs"]
mod conflicts_and_parsing;
#[path = "git_engine_tests/conflicts_rebase.rs"]
mod conflicts_rebase;
#[path = "git_engine_tests/crlf_and_edge_cases.rs"]
mod crlf_and_edge_cases;
#[path = "git_engine_tests/diff_commits_stash.rs"]
mod diff_commits_stash;
#[path = "git_engine_tests/extensions.rs"]
mod extensions;
#[path = "git_engine_tests/graph_watcher.rs"]
mod graph_watcher;
#[path = "git_engine_tests/history_bisect.rs"]
mod history_bisect;
#[path = "git_engine_tests/partial_staging.rs"]
mod partial_staging;
#[path = "git_engine_tests/status_worktree.rs"]
mod status_worktree;

use pathfinder_git::GitRepository;
use tempfile::TempDir;

pub(crate) fn setup_repo() -> (TempDir, GitRepository) {
    common::init_test_repo(true)
}
