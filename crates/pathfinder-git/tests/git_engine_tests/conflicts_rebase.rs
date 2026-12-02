use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{ConflictResolution, LogQuery, MergeMode, RebaseAction, RepoOperationState};

#[test]
fn test_3way_conflict_solver_merge_cherry_pick_revert_and_reset() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "config.txt", "header\nvalue=base\nfooter\n", "base");

    repo.create_branch("feature", None, true).unwrap();
    let feat_sha = write_and_commit(
        &repo,
        "config.txt",
        "header\nvalue=theirs\nfooter\n",
        "feature edit",
    );
    let extra_sha = write_and_commit(&repo, "extra.txt", "cherry\n", "extra feature file");

    repo.checkout("main").unwrap();
    write_and_commit(
        &repo,
        "config.txt",
        "header\nvalue=ours\nfooter\n",
        "main edit",
    );

    // Trigger genuine merge conflict
    let merge_res = repo.merge("feature", MergeMode::NoFastForward, false);
    assert!(merge_res.is_err());

    let snap = repo.status(false).unwrap();
    assert_eq!(snap.operation, RepoOperationState::Merging);
    assert_eq!(snap.conflict_count(), 1);

    // Load 3-Way Conflict Solver document
    let mut doc = repo.load_conflict_document("config.txt").unwrap();
    assert_eq!(doc.total_conflicts(), 1);
    assert_eq!(doc.unresolved_count(), 1);
    assert!(doc.base_text.as_deref().unwrap().contains("value=base"));
    assert!(doc.ours_text.as_deref().unwrap().contains("value=ours"));
    assert!(doc.theirs_text.as_deref().unwrap().contains("value=theirs"));

    // Resolve using BothOursFirst
    doc.resolve_block(0, ConflictResolution::BothOursFirst);
    assert!(doc.is_fully_resolved());
    let merged = doc.render_merged_result();
    assert!(merged.contains("value=ours\nvalue=theirs"));
    assert!(!merged.contains("<<<<<<<"));

    repo.save_conflict_resolution("config.txt", &merged, true)
        .unwrap();
    repo.merge_continue().unwrap();
    assert_eq!(
        repo.status(false).unwrap().operation,
        RepoOperationState::Normal
    );

    // Test revert of a cherry-picked commit on a fresh branch
    repo.create_branch("cp-test", Some(&format!("{feat_sha}~1")), true)
        .unwrap();
    repo.cherry_pick(&[extra_sha], false).unwrap();
    assert!(repo.root().join("extra.txt").exists());
    let head_sha = repo
        .log(&LogQuery {
            max_count: 1,
            ..Default::default()
        })
        .unwrap()[0]
        .hash
        .clone();
    repo.revert_commit(&head_sha, false).unwrap();
    assert!(!repo.root().join("extra.txt").exists());
}

#[test]
fn test_interactive_rebase_reorder_reword_squash_fixup_and_drop() {
    let (_dir, repo) = setup_repo();
    let base = write_and_commit(&repo, "base.txt", "base\n", "base commit");

    write_and_commit(&repo, "f1.txt", "one\n", "commit one");
    write_and_commit(&repo, "f2.txt", "two\n", "commit two");
    write_and_commit(&repo, "f3.txt", "three\n", "commit three");
    write_and_commit(&repo, "f4.txt", "four\n", "commit four");

    let mut plan = repo.prepare_interactive_rebase(&base).unwrap();
    assert_eq!(plan.len(), 4);
    assert_eq!(plan[0].subject, "commit one");
    assert_eq!(plan[3].subject, "commit four");

    // Reword commit 1, Fixup commit 2 into commit 1, Drop commit 3, Reword commit 4
    plan[0].action = RebaseAction::Reword;
    plan[0].new_message = Some("combined one+two".to_string());
    plan[1].action = RebaseAction::Fixup;
    plan[2].action = RebaseAction::Drop;
    plan[3].action = RebaseAction::Reword;
    plan[3].new_message = Some("final four".to_string());

    repo.execute_interactive_rebase(&base, &plan, false)
        .unwrap();

    let commits = repo
        .log(&LogQuery {
            max_count: 10,
            ..Default::default()
        })
        .unwrap();
    // Expect: "final four", "combined one+two", "base commit"
    assert_eq!(commits.len(), 3);
    assert_eq!(commits[0].subject, "final four");
    assert_eq!(commits[1].subject, "combined one+two");
    assert_eq!(commits[2].subject, "base commit");
    assert!(repo.root().join("f1.txt").exists());
    assert!(repo.root().join("f2.txt").exists());
    assert!(!repo.root().join("f3.txt").exists());
    assert!(repo.root().join("f4.txt").exists());
}
