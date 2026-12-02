use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{DiffOptions, LogQuery, MergeMode, RepoOperationState};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_commit_graph_log_search_blame_reflog_bisect_compare_and_patches() {
    let (_dir, repo) = setup_repo();
    let c1 = write_and_commit(
        &repo,
        "calc.rs",
        "fn add(a: i32, b: i32) -> i32 { a + b }\n",
        "feat: initial add",
    );
    write_and_commit(
        &repo,
        "calc.rs",
        "fn add(a: i32, b: i32) -> i32 { a + b }\nfn mul(a: i32, b: i32) -> i32 { a * b }\n",
        "feat: add mul",
    );

    // Branch + merge for multi-lane graph
    repo.create_branch("side", Some(&c1), true).unwrap();
    let side_c = write_and_commit(
        &repo,
        "side.rs",
        "pub const X: i32 = 9;\n",
        "side branch work",
    );
    repo.checkout("main").unwrap();
    repo.merge("side", MergeMode::NoFastForward, false).unwrap();

    // Multi-lane graph layout
    let graph = repo
        .log_graph(&LogQuery {
            all_refs: true,
            max_count: 50,
            ..Default::default()
        })
        .unwrap();
    assert!(graph.len() >= 4);
    assert!(
        graph
            .iter()
            .any(|r| r.commit.is_merge() && r.edges_to_parents.len() == 2)
    );
    assert!(graph.iter().any(|r| r.max_lanes >= 2));

    // Search by pickaxe `-S`
    let pickaxe = repo
        .log(&LogQuery {
            pickaxe_content: Some("fn mul".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(pickaxe.len(), 1);
    assert_eq!(pickaxe[0].subject, "feat: add mul");

    // Blame
    let blame = repo.blame("calc.rs", None).unwrap();
    assert_eq!(blame.len(), 2);
    assert_eq!(blame[0].summary, "feat: initial add");
    assert_eq!(blame[1].summary, "feat: add mul");

    // Reflog
    let reflog = repo.reflog(20).unwrap();
    assert!(!reflog.is_empty());

    // Compare two refs
    let cmp = repo
        .compare_refs(&c1, &side_c, &DiffOptions::default())
        .unwrap();
    assert_eq!(cmp.len(), 1);
    assert_eq!(cmp[0].new_path, "side.rs");

    // Export & Apply patch + Archive
    let patch_dir = TempDir::new().unwrap();
    let patch_file = patch_dir.path().join("change.patch");
    fs::write(repo.root().join("side.rs"), "pub const X: i32 = 99;\n").unwrap();
    repo.export_patch(false, &patch_file).unwrap();
    repo.discard_files(&["side.rs".to_string()]).unwrap();
    repo.apply_patch_file(&patch_file, false).unwrap();
    assert_eq!(
        fs::read_to_string(repo.root().join("side.rs")).unwrap(),
        "pub const X: i32 = 99;\n"
    );
    repo.discard_files(&["side.rs".to_string()]).unwrap();

    let archive_zip = patch_dir.path().join("snapshot.zip");
    repo.create_archive("HEAD", &archive_zip).unwrap();
    assert!(archive_zip.exists() && fs::metadata(&archive_zip).unwrap().len() > 0);

    // Git Bisect finds introduced bug commit
    let good = write_and_commit(&repo, "val.txt", "ok\n", "good state");
    let bad_introduced = write_and_commit(&repo, "val.txt", "BROKEN\n", "introduce bug");
    let head_bad = write_and_commit(&repo, "val.txt", "BROKEN_MORE\n", "later commit");

    let mut step = repo.bisect_start(&head_bad, &good).unwrap();
    let mut safety = 0;
    while step.first_bad_commit.is_none() && safety < 10 {
        let txt = fs::read_to_string(repo.root().join("val.txt")).unwrap();
        step = if txt.contains("BROKEN") {
            repo.bisect_bad(None).unwrap()
        } else {
            repo.bisect_good(None).unwrap()
        };
        safety += 1;
    }
    assert_eq!(
        step.first_bad_commit.as_deref(),
        Some(bad_introduced.as_str())
    );
    assert!(!repo.bisect_log().unwrap().is_empty());
    repo.bisect_reset().unwrap();
    assert_eq!(
        repo.status(false).unwrap().operation,
        RepoOperationState::Normal
    );

    // Maintenance: gc & fsck
    repo.fsck().unwrap();
    repo.gc().unwrap();
}
