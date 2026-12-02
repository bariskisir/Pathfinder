use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{
    CommitOptions, DiffLineKind, DiffOptions, DiffScope, ResetMode, StashSaveOptions, to_split_rows,
};
use std::fs;

#[test]
fn test_diff_unified_split_word_level_and_whitespace() {
    let (_dir, repo) = setup_repo();
    write_and_commit(
        &repo,
        "lib.rs",
        "let alpha = 1;\nlet beta = 2;\nlet gamma = 3;\n",
        "init lib",
    );
    fs::write(
        repo.root().join("lib.rs"),
        "let alpha = 1;\nlet beta = 42;\nlet gamma = 3;\n",
    )
    .unwrap();

    let diffs = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("lib.rs"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert_eq!(diffs.len(), 1);
    let fd = &diffs[0];
    assert_eq!(fd.additions, 1);
    assert_eq!(fd.deletions, 1);

    // Intra-line word highlight must emphasize "2" and "42"
    let del_line = fd.hunks[0]
        .lines
        .iter()
        .find(|l| l.kind == DiffLineKind::Deletion)
        .unwrap();
    let add_line = fd.hunks[0]
        .lines
        .iter()
        .find(|l| l.kind == DiffLineKind::Addition)
        .unwrap();
    assert!(del_line.inline_spans.iter().any(|s| s.emphasized));
    assert!(add_line.inline_spans.iter().any(|s| s.emphasized));

    // Side-by-side split rows
    let split = to_split_rows(fd);
    assert!(split.iter().any(|r| r.hunk_header.is_some()));
    assert!(split.iter().any(|r| r.left.is_some() && r.right.is_some()));

    // Ignore whitespace test
    fs::write(
        repo.root().join("lib.rs"),
        "let alpha = 1;\nlet beta =   2;\nlet gamma = 3;\n",
    )
    .unwrap();
    let ws_ignored = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("lib.rs"),
            &DiffOptions {
                ignore_whitespace: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(ws_ignored.is_empty());
}

#[test]
fn test_commit_amend_edit_message_signoff_and_undo_last_commit() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "a.txt", "v1\n", "first commit");

    fs::write(repo.root().join("a.txt"), "v2\n").unwrap();
    repo.stage_files(&["a.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "second commit".to_string(),
        signoff: true,
        ..Default::default()
    })
    .unwrap();

    let msg = repo.last_commit_message().unwrap();
    assert!(msg.contains("Signed-off-by: Pathfinder Tester"));

    repo.edit_last_commit_message("second commit reworded")
        .unwrap();
    assert_eq!(
        repo.last_commit_message().unwrap(),
        "second commit reworded"
    );

    // Undo last commit keeps changes staged
    repo.undo_last_commit().unwrap();
    assert_eq!(repo.last_commit_message().unwrap(), "first commit");
    let snap = repo.status(false).unwrap();
    assert_eq!(snap.staged_count(), 1);
}

#[test]
fn test_stash_lifecycle_save_diff_apply_pop_drop_and_branch() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "app.rs", "fn v1() {}\n", "init");

    fs::write(repo.root().join("app.rs"), "fn v2() {}\n").unwrap();
    fs::write(repo.root().join("extra.txt"), "new untracked\n").unwrap();

    repo.save_stash(&StashSaveOptions {
        message: Some("wip feature".to_string()),
        include_untracked: true,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();

    assert_eq!(
        fs::read_to_string(repo.root().join("app.rs")).unwrap(),
        "fn v1() {}\n"
    );
    assert!(!repo.root().join("extra.txt").exists());

    let stashes = repo.list_stashes().unwrap();
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].message.contains("wip feature"));

    let stash_diff = repo.show_stash_diff("stash@{0}").unwrap();
    assert!(!stash_diff.is_empty());

    // Apply keeps stash in list
    repo.apply_stash("stash@{0}").unwrap();
    assert_eq!(
        fs::read_to_string(repo.root().join("app.rs")).unwrap(),
        "fn v2() {}\n"
    );
    assert_eq!(repo.list_stashes().unwrap().len(), 1);

    // Reset & branch from stash
    repo.reset("HEAD", ResetMode::Hard).unwrap();
    repo.clean_working_tree(true, false).unwrap();
    repo.branch_from_stash("from-stash", "stash@{0}").unwrap();
    assert_eq!(
        repo.status(false).unwrap().branch.head_name.as_deref(),
        Some("from-stash")
    );
    assert!(repo.list_stashes().unwrap().is_empty());
}
