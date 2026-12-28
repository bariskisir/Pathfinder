use crate::git::{
    CommitOptions, DiffLineKind, DiffOptions, DiffScope, ResetMode, StashSaveOptions, to_split_rows,
};
use crate::tests::git::common::write_and_commit;
use crate::tests::git::setup_repo;
use std::fs;

#[test]
fn advanced_reset_preserves_unrelated_edits() {
    for mode in [ResetMode::Keep, ResetMode::Merge] {
        let (_dir, repo) = setup_repo();
        write_and_commit(&repo, "local.txt", "base\n", "base");
        let before = repo.status(false).unwrap().branch.oid;
        write_and_commit(&repo, "later.txt", "later\n", "later");
        fs::write(repo.root().join("local.txt"), "edit\n").unwrap();
        repo.reset("HEAD~1", mode).unwrap();
        assert_eq!(repo.status(false).unwrap().branch.oid, before);
        assert!(!repo.root().join("later.txt").exists());
        assert_eq!(fs::read_to_string(repo.root().join("local.txt")).unwrap(), "edit\n");
        assert!(repo.diff(&DiffScope::IndexVsHead, None, &DiffOptions::default()).unwrap().is_empty());
    }
}

#[test]
fn test_diff_unified_split_word_level_and_whitespace() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "lib.rs", "let alpha = 1;\nlet beta = 2;\nlet gamma = 3;\n", "init lib");
    fs::write(repo.root().join("lib.rs"), "let alpha = 1;\nlet beta = 42;\nlet gamma = 3;\n").unwrap();

    let diffs = repo.diff(&DiffScope::WorkingTreeVsIndex, Some("lib.rs"), &DiffOptions::default()).unwrap();
    assert_eq!(diffs.len(), 1);
    let fd = &diffs[0];
    assert_eq!(fd.additions, 1);
    assert_eq!(fd.deletions, 1);

    let del_line = fd.hunks[0].lines.iter().find(|l| l.kind == DiffLineKind::Deletion).unwrap();
    let add_line = fd.hunks[0].lines.iter().find(|l| l.kind == DiffLineKind::Addition).unwrap();
    assert!(del_line.inline_spans.iter().any(|s| s.emphasized));
    assert!(add_line.inline_spans.iter().any(|s| s.emphasized));

    let split: Vec<_> = to_split_rows(fd).collect();
    assert!(split.iter().any(|r| r.hunk_header.is_some()));
    assert!(split.iter().any(|r| r.left.is_some() && r.right.is_some()));

    fs::write(repo.root().join("lib.rs"), "let alpha = 1;\nlet beta =   2;\nlet gamma = 3;\n").unwrap();
    let ws_ignored = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("lib.rs"),
            &DiffOptions { ignore_whitespace: true, ..Default::default() },
        )
        .unwrap();
    assert!(ws_ignored.is_empty());
}

#[test]
fn working_diff_counts_long_lines_across_buffer_boundaries() {
    let (_dir, repo) = setup_repo();
    let tail = "x".repeat(130_000);
    let original = format!("old\n2\n3\n4\n5\n{tail}\nlast");
    write_and_commit(&repo, "long.txt", &original, "initial");
    for end in ["", "\n"] {
        let new = format!("new\n2\n3\n4\n5\n{tail}\nlast{end}");
        fs::write(repo.root().join("long.txt"), new).unwrap();
        let diffs = repo.diff(&DiffScope::WorkingTreeVsIndex, Some("long.txt"), &DiffOptions::default()).unwrap();
        assert_eq!(diffs[0].new_file_lines, Some(7));
    }
}

#[test]
fn test_commit_amend_edit_message_signoff_and_undo_last_commit() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "a.txt", "v1\n", "first commit");

    fs::write(repo.root().join("a.txt"), "v2\n").unwrap();
    repo.stage_files(&["a.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions { message: "second commit".to_string(), signoff: true, ..Default::default() })
        .unwrap();

    let msg = repo.last_commit_message().unwrap();
    assert!(msg.contains("Signed-off-by: Pathfinder Tester"));

    repo.edit_last_commit_message("second commit reworded").unwrap();
    assert_eq!(repo.last_commit_message().unwrap(), "second commit reworded");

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

    assert_eq!(fs::read_to_string(repo.root().join("app.rs")).unwrap(), "fn v1() {}\n");
    assert!(!repo.root().join("extra.txt").exists());

    let stashes = repo.list_stashes().unwrap();
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].message.contains("wip feature"));

    let stash_diff = repo.show_stash_diff("stash@{0}").unwrap();
    assert!(!stash_diff.is_empty());

    repo.apply_stash("stash@{0}").unwrap();
    assert_eq!(fs::read_to_string(repo.root().join("app.rs")).unwrap(), "fn v2() {}\n");
    assert_eq!(repo.list_stashes().unwrap().len(), 1);

    repo.reset("HEAD", ResetMode::Hard).unwrap();
    let preview = repo.clean_preview(true, crate::git::CleanScope::Untracked).unwrap();
    assert!(repo.clean_working_tree(true, crate::git::CleanScope::Untracked, &preview).unwrap());
    repo.branch_from_stash("from-stash", "stash@{0}").unwrap();
    assert_eq!(repo.status(false).unwrap().branch.head_name.as_deref(), Some("from-stash"));
    assert!(repo.list_stashes().unwrap().is_empty());
}
