use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{DiffLineKind, DiffOptions, DiffScope, MergeMode};
use std::fs;

#[test]
fn test_crlf_hunk_and_line_stage_unstage_discard() {
    let (_dir, repo) = setup_repo();
    let original = (1..=14).map(|i| format!("line{i}\r\n")).collect::<String>();
    write_and_commit(&repo, "win.txt", &original, "base crlf");

    let modified = [
        "line1",
        "line2_mod",
        "line2_extra",
        "line3",
        "line4",
        "line5",
        "line6",
        "line7",
        "line8",
        "line9",
        "line10",
        "line11",
        "line12",
        "line13_mod",
        "line14",
    ]
    .iter()
    .map(|l| format!("{l}\r\n"))
    .collect::<String>();
    fs::write(repo.root().join("win.txt"), &modified).unwrap();

    // 1. Stage bottom hunk on CRLF file
    let diffs = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("win.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert_eq!(diffs[0].hunks.len(), 2);
    assert!(diffs[0].hunks[0].lines.iter().any(|l| l.has_cr));
    repo.stage_hunk(&diffs[0], 1).unwrap();

    // 2. Stage single line (`line2_extra`) on CRLF file
    let wt = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("win.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    let extra_idx = wt[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.stage_lines(&wt[0], 0, &[extra_idx]).unwrap();
    let (_, idx_bytes, _) = repo.read_index_editor_contents("win.txt").unwrap();
    let idx = idx_bytes.unwrap();
    assert!(idx.contains("line2_extra\r\n"));
    assert!(idx.contains("line13_mod\r\n"));
    assert!(!idx.contains("line2_mod"));

    // 3. Unstage single line on CRLF file
    let staged = repo
        .diff(
            &DiffScope::IndexVsHead,
            Some("win.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    let st_idx = staged[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.unstage_lines(&staged[0], 0, &[st_idx]).unwrap();
    let (_, idx_after, _) = repo.read_index_editor_contents("win.txt").unwrap();
    assert!(!idx_after.as_deref().unwrap().contains("line2_extra"));

    // 4. Discard single line on CRLF file
    let wt2 = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("win.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    let disc_idx = wt2[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.discard_lines(&wt2[0], 0, &[disc_idx]).unwrap();
    let wt_after = fs::read_to_string(repo.root().join("win.txt")).unwrap();
    assert!(!wt_after.contains("line2_extra"));
    assert!(wt_after.contains("line2_mod\r\n"));
}

#[test]
fn test_partial_line_unstage_new_file_and_stage_deleted_file() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "del.txt", "one\ntwo\nthree\n", "base");

    // Partial unstage on a newly staged (`Added`) file
    fs::write(repo.root().join("added.txt"), "a\nb\nc\n").unwrap();
    repo.stage_files(&["added.txt".to_string()]).unwrap();
    let staged = repo
        .diff(
            &DiffScope::IndexVsHead,
            Some("added.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert!(staged[0].is_new_file);
    let b_idx = staged[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "b")
        .unwrap();
    repo.unstage_lines(&staged[0], 0, &[b_idx]).unwrap();
    let (_, idx_added, _) = repo.read_index_editor_contents("added.txt").unwrap();
    assert_eq!(idx_added.as_deref(), Some("a\nc\n"));

    // Partial stage on a deleted working-tree file
    fs::remove_file(repo.root().join("del.txt")).unwrap();
    let wt_del = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("del.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert!(wt_del[0].is_deleted_file);
    let two_idx = wt_del[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Deletion && l.content == "two")
        .unwrap();
    repo.stage_lines(&wt_del[0], 0, &[two_idx]).unwrap();
    let (_, idx_del, _) = repo.read_index_editor_contents("del.txt").unwrap();
    assert_eq!(idx_del.as_deref(), Some("one\nthree\n"));
}

#[test]
fn test_merge_commit_diff_changed_files_and_revert() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "base.txt", "root\n", "root commit");

    repo.create_branch("feature/side", None, true).unwrap();
    write_and_commit(&repo, "side.txt", "from side\n", "side work");

    repo.checkout("main").unwrap();
    write_and_commit(&repo, "main.txt", "from main\n", "main work");
    repo.merge("feature/side", MergeMode::NoFastForward, false)
        .unwrap();

    let merge_sha = repo.log(&Default::default()).unwrap()[0].hash.clone();
    let files = repo.commit_changed_files(&merge_sha).unwrap();
    assert!(
        files.iter().any(|f| f.path == "side.txt"),
        "merge commit must list changed files relative to first parent"
    );
    let diffs = repo
        .diff(
            &DiffScope::Commit(merge_sha.clone()),
            None,
            &DiffOptions::default(),
        )
        .unwrap();
    assert!(
        diffs.iter().any(|d| d.new_path == "side.txt"),
        "merge commit diff must not be empty"
    );

    // Reverting a merge commit must pass `-m 1` and succeed cleanly
    repo.revert_commit(&merge_sha, false).unwrap();
    assert!(!repo.root().join("side.txt").exists());
    assert!(repo.root().join("main.txt").exists());
}
