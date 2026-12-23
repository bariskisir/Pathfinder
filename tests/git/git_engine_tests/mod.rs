mod branches_remotes;
mod conflicts_and_parsing;
#[path = "history/conflicts_rebase.rs"]
mod conflicts_rebase;
mod crlf_and_edge_cases;
#[path = "history/diff_commits_stash.rs"]
mod diff_commits_stash;
mod extensions;
#[path = "history/graph_watcher.rs"]
mod graph_watcher;
#[path = "history/history_bisect.rs"]
mod history_bisect;
mod partial_staging;
mod status_worktree;
