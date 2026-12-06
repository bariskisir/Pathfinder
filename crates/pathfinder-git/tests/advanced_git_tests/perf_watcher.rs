use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{
    CommitEntry, RepoWatcher, compute_commit_graph, is_relevant_repo_path,
    parse_unified_diff_with_limit,
};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn test_diff_truncation_word_diff_cpu_guard_and_5000_commit_graph_perf() {
    // 1. Huge 10,000-line unified diff truncated cleanly at 500 lines
    let mut raw = String::from(
        "diff --git a/big.txt b/big.txt\nindex 1111111..2222222 100644\n--- a/big.txt\n+++ b/big.txt\n@@ -1,5000 +1,5000 @@\n",
    );
    for i in 0..5000 {
        raw.push_str(&format!("-old line {i}\n"));
    }
    for i in 0..5000 {
        raw.push_str(&format!("+new line {i}\n"));
    }

    let t0 = Instant::now();
    let parsed = parse_unified_diff_with_limit(&raw, true, 500);
    assert_eq!(parsed.len(), 1);
    let fd = &parsed[0];
    assert!(
        fd.truncated,
        "diff exceeding max_lines must set truncated=true"
    );
    assert!(
        fd.total_lines > 500,
        "total_lines must record full diff size"
    );
    let kept_lines: usize = fd.hunks.iter().map(|h| h.lines.len()).sum();
    assert!(
        kept_lines <= 500,
        "kept lines ({kept_lines}) must respect max_lines"
    );
    assert!(
        t0.elapsed().as_secs_f32() < 2.0,
        "truncated 10k-line diff parsing must stay responsive"
    );

    // 2. Minified 6,000-byte single-line diff must bypass word-diff LCS cleanly
    let long_a = "x".repeat(6000);
    let long_b = "y".repeat(6000);
    let minified = format!(
        "diff --git a/bundle.min.js b/bundle.min.js\n--- a/bundle.min.js\n+++ b/bundle.min.js\n@@ -1,1 +1,1 @@\n-{long_a}\n+{long_b}\n"
    );
    let t1 = Instant::now();
    let parsed_min = parse_unified_diff_with_limit(&minified, true, 4000);
    assert_eq!(parsed_min.len(), 1);
    assert!(
        t1.elapsed().as_millis() < 500,
        "minified line diff must guard word-level LCS CPU usage"
    );

    // 3. 5,000-commit graph layout stress test + color wrap guard
    let mut commits = Vec::with_capacity(5000);
    for i in 0..5000usize {
        let mut parents = Vec::new();
        if i + 1 < 5000 {
            parents.push(format!("{:040x}", i + 1));
        }
        if i % 25 == 0 && i + 5 < 5000 {
            parents.push(format!("{:040x}", i + 5));
        }
        commits.push(CommitEntry {
            hash: format!("{i:040x}"),
            short_hash: format!("{i:07x}"),
            parents,
            author_name: "Bench".into(),
            author_email: "b@pf.dev".into(),
            author_timestamp: 1_700_000_000 - (i as i64) * 10,
            subject: format!("commit {i}"),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        });
    }
    let t2 = Instant::now();
    let rows = compute_commit_graph(commits);
    assert_eq!(rows.len(), 5000);
    assert!(rows.iter().all(|r| r.color_idx < 16));
    assert!(
        t2.elapsed().as_secs_f32() < 3.0,
        "5,000-commit graph layout should stay responsive"
    );
}

#[test]
fn test_watcher_ignores_build_dirs_and_detects_source_edits() {
    let (dir, repo) = make_repo();
    write_and_commit(&repo, "src/lib.rs", "pub fn x() {}\n", "init");

    // Path relevance filter checks for large-repo churn directories
    let root = dir.path();
    assert!(!is_relevant_repo_path(
        root,
        &root.join("node_modules/pkg/index.js")
    ));
    assert!(!is_relevant_repo_path(
        root,
        &root.join("target/debug/deps/foo.rlib")
    ));
    assert!(!is_relevant_repo_path(
        root,
        &root.join(".git/objects/ab/123456")
    ));
    assert!(!is_relevant_repo_path(root, &root.join(".git/index.lock")));
    assert!(!is_relevant_repo_path(root, &root.join("dist/bundle.js")));
    assert!(!is_relevant_repo_path(
        root,
        &root.join(".venv/lib/site.py")
    ));
    assert!(is_relevant_repo_path(root, &root.join("src/lib.rs")));
    assert!(is_relevant_repo_path(root, &root.join(".git/HEAD")));

    // Live RepoWatcher drain_changed() smoke test
    let watcher = RepoWatcher::watch(dir.path(), Duration::from_millis(80)).unwrap();
    fs::write(dir.path().join("src/lib.rs"), "pub fn x() { 1 }\n").unwrap();
    let mut saw_change = false;
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(50));
        if watcher.drain_changed() {
            saw_change = true;
            break;
        }
    }
    assert!(saw_change, "RepoWatcher must report genuine source edit");
    assert!(!watcher.drain_changed(), "drain_changed must clear queue");
}
