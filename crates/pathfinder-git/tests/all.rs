//! Aggregated integration test binary for `pathfinder-git`.
//!
//! All integration suites share one binary to minimize link time.

// Integration test harnesses use `unwrap`/`expect` in setup helpers outside `#[test]` bodies.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

#[path = "advanced_git_tests/mod.rs"]
mod advanced_git_tests;
#[path = "force_push/mod.rs"]
mod force_push;
#[path = "git_engine_tests/mod.rs"]
mod git_engine_tests;
#[path = "hosting/mod.rs"]
mod hosting;
#[path = "live_remote_tests/mod.rs"]
mod live_remote_tests;
#[path = "runner/mod.rs"]
mod runner;

pub(crate) use live_remote_tests::live_remote_url;
pub(crate) use live_remote_tests::unique_suffix;

use pathfinder_git::CommitEntry;
use pathfinder_git::GitRepository;
use pathfinder_git::compute_commit_graph;
use pathfinder_git::parse_unified_diff;
use tempfile::TempDir;

pub(crate) fn make_repo() -> (TempDir, GitRepository) {
    common::init_test_repo(false)
}

pub(crate) fn setup_repo() -> (TempDir, GitRepository) {
    common::init_test_repo(true)
}

#[test]
fn snapshot_commit_graph_and_unified_diff_structure() {
    let commits = vec![
        CommitEntry {
            hash: "3333333".into(),
            short_hash: "3333333".into(),
            parents: vec!["2222222".into(), "1111111".into()],
            author_name: "Dev".into(),
            author_email: "dev@pathfinder.dev".into(),
            author_timestamp: 1_700_000_300,
            subject: "merge feature".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: true,
        },
        CommitEntry {
            hash: "2222222".into(),
            short_hash: "2222222".into(),
            parents: vec!["0000000".into()],
            author_name: "Dev".into(),
            author_email: "dev@pathfinder.dev".into(),
            author_timestamp: 1_700_000_200,
            subject: "feature work".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
        CommitEntry {
            hash: "1111111".into(),
            short_hash: "1111111".into(),
            parents: vec!["0000000".into()],
            author_name: "Dev".into(),
            author_email: "dev@pathfinder.dev".into(),
            author_timestamp: 1_700_000_100,
            subject: "main work".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
        CommitEntry {
            hash: "0000000".into(),
            short_hash: "0000000".into(),
            parents: Vec::new(),
            author_name: "Dev".into(),
            author_email: "dev@pathfinder.dev".into(),
            author_timestamp: 1_700_000_000,
            subject: "initial".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
    ];
    let graph = compute_commit_graph(commits);
    let summary: Vec<(String, usize, usize, usize)> = graph
        .iter()
        .map(|r| {
            (
                r.commit.short_hash.clone(),
                r.column,
                r.edges_to_parents.len(),
                r.max_lanes,
            )
        })
        .collect();
    insta::assert_json_snapshot!("commit_graph_merge_layout", summary);

    let patch = "\
diff --git a/src/lib.rs b/src/lib.rs
index 1111111..2222222 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,4 @@
 pub fn greet() {
-    let x = 1;
+    let x = 2;
+    let y = 3;
 }
";
    let parsed = parse_unified_diff(patch, /*compute_word_diff*/ true);
    insta::assert_json_snapshot!("unified_diff_single_hunk", parsed);
}
