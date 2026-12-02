use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::CommitOptions;
use std::fs;

#[test]
fn test_git_notes_crud_and_namespaces() {
    let (_d, repo) = make_repo();
    let c1 = write_and_commit(&repo, "hello.txt", "hello\n", "initial");

    assert!(repo.get_note(&c1, None).unwrap().is_none());
    repo.set_note(&c1, "Reviewed-by: Alice", None).unwrap();
    assert_eq!(
        repo.get_note(&c1, None).unwrap().as_deref(),
        Some("Reviewed-by: Alice")
    );
    let listed = repo.list_notes(None).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].commit_hash, c1);

    // Custom namespace isolation
    repo.set_note(&c1, "CI passed", Some("ci-results")).unwrap();
    assert_eq!(
        repo.get_note(&c1, Some("ci-results")).unwrap().as_deref(),
        Some("CI passed")
    );

    repo.remove_note(&c1, None).unwrap();
    assert!(repo.get_note(&c1, None).unwrap().is_none());
}

#[test]
fn test_sparse_checkout_init_set_and_disable() {
    let (_d, repo) = make_repo();
    write_and_commit(&repo, "dir_a/a.txt", "A\n", "add a");
    write_and_commit(&repo, "dir_b/b.txt", "B\n", "add b");

    let initial = repo.sparse_checkout_status().unwrap();
    assert!(!initial.enabled);

    repo.sparse_checkout_init(true).unwrap();
    repo.sparse_checkout_set(&["dir_a".to_string()], true)
        .unwrap();
    let active = repo.sparse_checkout_status().unwrap();
    assert!(active.enabled);
    assert!(repo.root().join("dir_a/a.txt").exists());
    assert!(!repo.root().join("dir_b/b.txt").exists());

    repo.sparse_checkout_disable().unwrap();
    assert!(repo.root().join("dir_b/b.txt").exists());
    assert!(!repo.sparse_checkout_status().unwrap().enabled);
}

#[test]
fn test_rerere_toggle_and_status() {
    let (_d, repo) = make_repo();
    write_and_commit(&repo, "a.txt", "base\n", "init");

    repo.rerere_set_enabled(true).unwrap();
    let st = repo.rerere_status().unwrap();
    assert!(st.enabled);

    repo.rerere_set_enabled(false).unwrap();
    let st2 = repo.rerere_status().unwrap();
    assert!(!st2.enabled);
}

#[test]
fn test_git_grep_and_file_history_follow() {
    let (_d, repo) = make_repo();
    write_and_commit(
        &repo,
        "src/old_name.rs",
        "fn unique_needle() {}\n",
        "create file",
    );
    fs::rename(
        repo.root().join("src/old_name.rs"),
        repo.root().join("src/new_name.rs"),
    )
    .unwrap();
    fs::write(
        repo.root().join("src/new_name.rs"),
        "fn unique_needle() {}\nfn second_fn() {}\n",
    )
    .unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "rename and edit".into(),
        ..Default::default()
    })
    .unwrap();

    let matches = repo.grep("unique_needle", true, false, None).unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].path, "src/new_name.rs");
    assert_eq!(matches[0].line_number, 1);

    let history = repo.file_history("src/new_name.rs", 20).unwrap();
    assert_eq!(
        history.len(),
        2,
        "--follow must track history across rename"
    );
}

#[test]
fn test_hooks_manager_and_lfs_tracking_and_commit_template() {
    let (_d, repo) = make_repo();
    write_and_commit(&repo, "README.md", "# Test\n", "init");

    // Hooks CRUD + toggle
    let hook_path = repo
        .write_hook("pre-commit", "#!/bin/sh\nexit 0\n", true)
        .unwrap();
    assert!(hook_path.is_file());
    let hooks = repo.list_hooks().unwrap();
    assert!(hooks.iter().any(|h| h.name == "pre-commit" && h.enabled));

    repo.toggle_hook("pre-commit", false).unwrap();
    let hooks_after = repo.list_hooks().unwrap();
    assert!(
        hooks_after
            .iter()
            .any(|h| h.name == "pre-commit" && !h.enabled)
    );

    // LFS tracking pattern roundtrip (works with or without git-lfs binary)
    repo.lfs_track("*.psd").unwrap();
    assert!(
        repo.lfs_tracked_patterns()
            .iter()
            .any(|p| p.contains("*.psd"))
    );
    repo.lfs_untrack("*.psd").unwrap();
    assert!(
        !repo
            .lfs_tracked_patterns()
            .iter()
            .any(|p| p.contains("*.psd"))
    );

    // Commit template reading
    fs::write(repo.root().join(".gitmessage"), "feat: template summary\n").unwrap();
    assert_eq!(
        repo.read_commit_template().as_deref(),
        Some("feat: template summary\n")
    );
}
