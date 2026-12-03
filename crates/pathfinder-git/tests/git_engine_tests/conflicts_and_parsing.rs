use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_git::{
    ConflictBlock, ConflictDocument, DiffOptions, DiffScope, GitCommandSpec, GitRepository,
    MergeMode, OutputLog, RebaseAction, RefKind, SystemGitRunner,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_delete_modify_conflict_load_and_resolve() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "shared.txt", "v1\n", "base");

    repo.create_branch("modify-side", None, true).unwrap();
    write_and_commit(&repo, "shared.txt", "v2 modified\n", "modify shared");

    repo.checkout("main").unwrap();
    fs::remove_file(repo.root().join("shared.txt")).unwrap();
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["rm", "--", "shared.txt"],
        ))
        .unwrap();
    repo.commit(&pathfinder_git::CommitOptions {
        message: "delete shared".to_string(),
        ..Default::default()
    })
    .unwrap();

    // Merging modify-side into main creates a DU delete/modify conflict
    let merge_res = repo.merge("modify-side", MergeMode::Default, false);
    assert!(merge_res.is_err());

    let doc = repo.load_conflict_document("shared.txt").unwrap();
    assert!(
        !doc.blocks.is_empty(),
        "delete/modify conflict must synthesize a conflict block"
    );

    // Resolving with `ours` (`use_theirs = false`, which deleted the file) must run `git rm` cleanly
    repo.resolve_conflict_side("shared.txt", false).unwrap();
    let status = repo.status(false).unwrap();
    assert_eq!(status.conflict_count(), 0);
    assert!(!repo.root().join("shared.txt").exists());
}

#[test]
fn test_interactive_rebase_squash_then_fixup_preserves_custom_message() {
    let (_dir, repo) = setup_repo();
    let base = write_and_commit(&repo, "a.txt", "a\n", "commit A");
    write_and_commit(&repo, "b.txt", "b\n", "commit B");
    write_and_commit(&repo, "c.txt", "c\n", "commit C");
    write_and_commit(&repo, "d.txt", "d\n", "commit D");

    let mut items = repo.prepare_interactive_rebase(&base).unwrap();
    assert_eq!(items.len(), 3);
    items[1].action = RebaseAction::Squash;
    items[1].new_message = Some("combined B C D message".to_string());
    items[2].action = RebaseAction::Fixup;

    repo.execute_interactive_rebase(&base, &items, true)
        .unwrap();
    assert_eq!(
        repo.commit_full_message("HEAD").unwrap().trim(),
        "combined B C D message"
    );
    assert!(repo.root().join("b.txt").exists());
    assert!(repo.root().join("c.txt").exists());
    assert!(repo.root().join("d.txt").exists());
}

#[test]
fn test_conflict_parser_ignores_markdown_equals_banner() {
    let raw = "\
<<<<<<< HEAD
======= Banner Title =======
ours_line
=======
theirs_line
>>>>>>> topic
";
    let doc = ConflictDocument::from_working_tree("README.md", raw, None, None, None);
    assert_eq!(doc.total_conflicts(), 1);
    let ConflictBlock::Conflict {
        ours_lines,
        theirs_lines,
        ..
    } = &doc.blocks[0]
    else {
        panic!("expected conflict block");
    };
    assert_eq!(
        ours_lines,
        &vec![
            "======= Banner Title =======".to_string(),
            "ours_line".to_string()
        ]
    );
    assert_eq!(theirs_lines, &vec!["theirs_line".to_string()]);
}

#[test]
fn test_full_ref_decorations_remotes_with_spaces_grep_errors_and_unborn_diff() {
    // 1. Unborn repo: WorkingTreeVsHead must work against empty tree
    let unborn_dir = TempDir::new().unwrap();
    let unborn = GitRepository::init(
        unborn_dir.path(),
        Some("main"),
        SystemGitRunner::new(None, OutputLog::new()),
    )
    .unwrap();
    fs::write(unborn.root().join("hello.txt"), "hi\n").unwrap();
    unborn.stage_files(&["hello.txt".to_string()]).unwrap();
    let unborn_diffs = unborn
        .diff(&DiffScope::WorkingTreeVsHead, None, &DiffOptions::default())
        .unwrap();
    assert_eq!(unborn_diffs.len(), 1);

    // 2. Slash local branch classified as LocalBranch (not RemoteBranch)
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "file.rs", "fn demo() {}\n", "init");
    repo.create_branch("feature/login", None, false).unwrap();
    let commits = repo.log(&Default::default()).unwrap();
    let slash_ref = commits[0]
        .refs
        .iter()
        .find(|r| r.name == "feature/login")
        .expect("feature/login decoration must exist");
    assert_eq!(slash_ref.kind, RefKind::LocalBranch);

    // 3. Remote URL containing spaces parsed intact
    let spaced_url = "C:/tmp/my remote repo/test.git";
    repo.add_remote("spaced", spaced_url).unwrap();
    let remotes = repo.list_remotes().unwrap();
    let spaced = remotes.iter().find(|r| r.name == "spaced").unwrap();
    assert_eq!(spaced.fetch_url, spaced_url);
    assert_eq!(spaced.push_url, spaced_url);

    // 4. `grep` returns empty on exit 1 and error on invalid regex
    let none = repo.grep("no_such_symbol_xyz", false, false, None).unwrap();
    assert!(none.is_empty());
    assert!(repo.grep("[invalid_regex", false, true, None).is_err());

    // 5. `write_index_content` preserves executable mode 100755
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["update-index", "--chmod=+x", "file.rs"],
        ))
        .unwrap();
    repo.write_index_content("file.rs", b"fn updated() {}\n")
        .unwrap();
    let stage = repo
        .runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["ls-files", "--stage", "--", "file.rs"],
        ))
        .unwrap();
    assert!(stage.stdout_lossy().starts_with("100755 "));
}
