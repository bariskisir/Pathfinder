use crate::setup_repo;
use pathfinder_git::{CommitEntry, RepoWatcher, compute_commit_graph, is_relevant_repo_path};
use std::fs;
use std::path::Path;
use std::time::Duration;

#[test]
fn test_watcher_filtering_and_live_notification() {
    let (dir, _repo) = setup_repo();
    assert!(!is_relevant_repo_path(
        dir.path(),
        &dir.path().join(".git/objects/ab/123456")
    ));
    assert!(is_relevant_repo_path(
        dir.path(),
        &dir.path().join(".git/index")
    ));
    assert!(is_relevant_repo_path(
        dir.path(),
        &dir.path().join("src/main.rs")
    ));

    let watcher = RepoWatcher::watch(dir.path(), Duration::from_millis(20)).unwrap();
    fs::write(dir.path().join("watch_trigger.txt"), "hello").unwrap();
    let signal = watcher.recv_timeout(Duration::from_secs(3));
    assert!(signal.is_some(), "watcher should emit signal on file write");
}

#[test]
fn test_pure_graph_layout_handles_octopus_and_parallel_branches() {
    let commits = vec![
        CommitEntry {
            hash: "m".into(),
            short_hash: "m".into(),
            parents: vec!["a".into(), "b".into()],
            author_name: "Dev".into(),
            author_email: "d@e".into(),
            author_timestamp: 4,
            subject: "merge".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
        CommitEntry {
            hash: "b".into(),
            short_hash: "b".into(),
            parents: vec!["root".into()],
            author_name: "Dev".into(),
            author_email: "d@e".into(),
            author_timestamp: 3,
            subject: "branch b".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
        CommitEntry {
            hash: "a".into(),
            short_hash: "a".into(),
            parents: vec!["root".into()],
            author_name: "Dev".into(),
            author_email: "d@e".into(),
            author_timestamp: 2,
            subject: "branch a".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
        CommitEntry {
            hash: "root".into(),
            short_hash: "root".into(),
            parents: Vec::new(),
            author_name: "Dev".into(),
            author_email: "d@e".into(),
            author_timestamp: 1,
            subject: "root".into(),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        },
    ];

    let rows = compute_commit_graph(commits);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].column, 0);
    assert_eq!(rows[0].edges_to_parents.len(), 2);
    // `b` is placed on column 1 while `a` passes down column 0
    assert_eq!(rows[1].column, 1);
    assert_eq!(rows[2].column, 0);
    // Root collapses cleanly back into column 0
    assert_eq!(rows[3].column, 0);
    let _ = Path::new(".");
}
