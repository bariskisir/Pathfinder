use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{DiffLineKind, DiffOptions, DiffScope};
use std::fs;

#[test]
fn test_hunk_and_single_line_stage_unstage_discard_and_index_editor() {
    let (_dir, repo) = setup_repo();
    let original = "line1\nline2\nline3\nline4\nline5\nline6\nline7\nline8\nline9\nline10\nline11\nline12\nline13\nline14\n";
    write_and_commit(&repo, "notes.txt", original, "base file");

    // Edit near top (hunk 0) and near bottom (hunk 1) far enough apart for 2 distinct hunks
    let modified = "line1\nline2_mod\nline2_extra\nline3\nline4\nline5\nline6\nline7\nline8\nline9\nline10\nline11\nline12\nline13_mod\nline14\n";
    fs::write(repo.root().join("notes.txt"), modified).unwrap();

    // 1. Stage ONLY hunk 1 (bottom)
    let diffs = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("notes.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert_eq!(diffs[0].hunks.len(), 2);
    repo.stage_hunk(&diffs[0], 1).unwrap();

    let (_, index_after_hunk, _) = repo.read_index_editor_contents("notes.txt").unwrap();
    let idx_text = index_after_hunk.unwrap();
    assert!(idx_text.contains("line13_mod"));
    assert!(!idx_text.contains("line2_mod"));

    // 2. Stage ONLY a single selected addition line (`line2_extra`) from remaining hunk 0
    let wt_diffs = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("notes.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    assert_eq!(wt_diffs[0].hunks.len(), 1);
    let extra_idx = wt_diffs[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.stage_lines(&wt_diffs[0], 0, &[extra_idx]).unwrap();

    let (_, index_after_line, _) = repo.read_index_editor_contents("notes.txt").unwrap();
    let idx_text2 = index_after_line.unwrap();
    assert!(
        idx_text2.contains("line2_extra"),
        "selected line must be staged"
    );
    assert!(
        idx_text2.contains("line2\n"),
        "unselected deletion must remain in index"
    );
    assert!(
        !idx_text2.contains("line2_mod"),
        "unselected addition must NOT be staged"
    );

    // 3. Unstage ONLY `line2_extra` from Index
    let staged_diffs = repo
        .diff(
            &DiffScope::IndexVsHead,
            Some("notes.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    let staged_extra_idx = staged_diffs[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.unstage_lines(&staged_diffs[0], 0, &[staged_extra_idx])
        .unwrap();

    let (_, index_after_unstage, _) = repo.read_index_editor_contents("notes.txt").unwrap();
    let idx_text3 = index_after_unstage.unwrap();
    assert!(!idx_text3.contains("line2_extra"));
    assert!(
        idx_text3.contains("line13_mod"),
        "other staged hunk must stay intact"
    );

    // 4. Discard ONLY `line2_extra` from Working Tree
    let wt_diffs2 = repo
        .diff(
            &DiffScope::WorkingTreeVsIndex,
            Some("notes.txt"),
            &DiffOptions::default(),
        )
        .unwrap();
    let discard_idx = wt_diffs2[0].hunks[0]
        .lines
        .iter()
        .position(|l| l.kind == DiffLineKind::Addition && l.content == "line2_extra")
        .unwrap();
    repo.discard_lines(&wt_diffs2[0], 0, &[discard_idx])
        .unwrap();

    let wt_after_discard = fs::read_to_string(repo.root().join("notes.txt")).unwrap();
    assert!(!wt_after_discard.contains("line2_extra"));
    assert!(
        wt_after_discard.contains("line2_mod"),
        "other working-tree edit must remain"
    );

    // 5. Direct Index Editor write
    repo.write_index_content("notes.txt", b"custom index editor content\n")
        .unwrap();
    let (_, idx_direct, _) = repo.read_index_editor_contents("notes.txt").unwrap();
    assert_eq!(idx_direct.as_deref(), Some("custom index editor content\n"));
}
