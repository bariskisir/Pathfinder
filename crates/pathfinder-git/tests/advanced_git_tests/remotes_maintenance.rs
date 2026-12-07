use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{GitCommandSpec, PushOptions};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn test_clean_preview_bundle_format_patch_and_remote_delete() {
    let (dir, repo) = make_repo();
    write_and_commit(&repo, "base.txt", "one\n", "first");
    write_and_commit(&repo, "base.txt", "two\n", "second");

    // Clean preview dry-run
    fs::write(repo.root().join("junk.tmp"), "temp").unwrap();
    let preview = repo.clean_preview(true, false).unwrap();
    assert!(preview.iter().any(|p| p == "junk.tmp"));
    assert!(repo.root().join("junk.tmp").exists());
    repo.clean_working_tree(true, false).unwrap();
    assert!(!repo.root().join("junk.tmp").exists());

    // Bundle create & verify
    let bundle_path = dir.path().join("export.bundle");
    repo.create_bundle(&bundle_path, &["--all"]).unwrap();
    assert!(bundle_path.is_file());
    let verify_out = repo.verify_bundle(&bundle_path).unwrap();
    assert!(verify_out.to_lowercase().contains("okay"));

    // Format-patch export
    let patch_dir = dir.path().join("patches");
    let patches = repo.format_patch("-1", &patch_dir).unwrap();
    assert_eq!(patches.len(), 1);
    assert!(Path::new(&patches[0]).is_file());

    // Remote tag & branch deletion against bare remote
    let bare = TempDir::new().unwrap();
    repo.runner()
        .run(&GitCommandSpec::new(bare.path(), ["init", "--bare"]))
        .unwrap();
    repo.add_remote("origin", bare.path().to_str().unwrap())
        .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("main".into()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();
    repo.create_branch("temp-feature", None, false).unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("temp-feature".into()),
        ..Default::default()
    })
    .unwrap();
    repo.delete_remote_branch("origin", "temp-feature").unwrap();

    repo.create_tag("v0.0.1", None, Some("test tag")).unwrap();
    repo.push_tag("origin", "v0.0.1").unwrap();
    repo.delete_remote_tag("origin", "v0.0.1").unwrap();
}

#[test]
fn test_remote_add_full_edit_push_url_and_test_connection() {
    let (_d, repo) = make_repo();
    write_and_commit(&repo, "main.txt", "hello\n", "init");

    let bare1 = TempDir::new().unwrap();
    let bare2 = TempDir::new().unwrap();
    let bare_push = TempDir::new().unwrap();
    for b in [&bare1, &bare2, &bare_push] {
        repo.runner()
            .run(&GitCommandSpec::new(b.path(), ["init", "--bare"]))
            .unwrap();
    }

    let url1 = bare1.path().to_str().unwrap();
    let url2 = bare2.path().to_str().unwrap();
    let push_url = bare_push.path().to_str().unwrap();

    // Add remote with separate fetch & push URLs
    repo.add_remote_full("origin", url1, Some(push_url))
        .unwrap();
    let remotes = repo.list_remotes().unwrap();
    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0].name, "origin");
    assert_eq!(remotes[0].fetch_url, url1);
    assert_eq!(remotes[0].push_url, push_url);

    // Push a branch to bare1 directly via URL so test_remote_connection sees >= 1 head
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["push", url1, "HEAD:refs/heads/main"],
        ))
        .unwrap();
    let heads = repo.test_remote_connection(url1).unwrap();
    assert!(heads >= 1, "expected at least 1 head on bare1, got {heads}");

    // Invalid remote URL returns an error cleanly
    assert!(
        repo.test_remote_connection("file:///nonexistent_pathfinder_remote_xyz_12345")
            .is_err()
    );

    // Update remote: rename + change fetch URL + clear custom push URL
    repo.update_remote("origin", "upstream", url2, None)
        .unwrap();
    let updated = repo.list_remotes().unwrap();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0].name, "upstream");
    assert_eq!(updated[0].fetch_url, url2);
    assert_eq!(updated[0].push_url, url2);

    // Update remote: keep name, set distinct push URL again
    repo.update_remote("upstream", "upstream", url2, Some(push_url))
        .unwrap();
    let updated2 = repo.list_remotes().unwrap();
    assert_eq!(updated2[0].push_url, push_url);

    repo.remove_remote("upstream").unwrap();
    assert!(repo.list_remotes().unwrap().is_empty());
}

#[test]
fn test_large_repo_status_options_directory_tree_fast_and_tracked_files() {
    let (_d, repo) = make_repo();
    write_and_commit(&repo, ".gitignore", "build_out/\n*.log\n", "add gitignore");
    write_and_commit(&repo, "src/a.rs", "pub fn a() {}\n", "add a");
    write_and_commit(&repo, "src/sub/b.rs", "pub fn b() {}\n", "add b");
    write_and_commit(&repo, "docs/guide.md", "# Guide\n", "add guide");

    // Create ignored directory with many files & one modified tracked file
    fs::create_dir_all(repo.root().join("build_out")).unwrap();
    for i in 0..20 {
        fs::write(
            repo.root().join(format!("build_out/artifact_{i}.o")),
            "binary",
        )
        .unwrap();
    }
    fs::write(repo.root().join("debug.log"), "ignored log").unwrap();
    fs::write(repo.root().join("src/a.rs"), "pub fn a() { /* mod */ }\n").unwrap();

    // Status without ignored files skips ignored entries completely
    let snap = repo.status_with_options(false, false).unwrap();
    assert!(snap.entries.iter().any(|e| e.path == "src/a.rs"));
    assert!(
        !snap
            .entries
            .iter()
            .any(pathfinder_git::FileStatusEntry::is_ignored),
        "status_with_options(false, false) must NOT include ignored entries"
    );

    // With include_ignored = true, ignored entries appear
    let with_ign = repo.status_with_options(false, true).unwrap();
    assert!(
        with_ign
            .entries
            .iter()
            .any(pathfinder_git::FileStatusEntry::is_ignored)
    );

    // directory_tree_fast builds O(changed) tree without filesystem walk
    let tree = repo.directory_tree_fast(&snap);
    assert_eq!(tree.changed_count, 1);
    assert_eq!(tree.children.len(), 1);
    assert_eq!(tree.children[0].name, "src");

    // list_tracked_files lists every tracked file sorted
    let tracked = repo.list_tracked_files().unwrap();
    assert!(tracked.contains(&"src/a.rs".to_string()));
    assert!(tracked.contains(&"src/sub/b.rs".to_string()));
    assert!(tracked.contains(&"docs/guide.md".to_string()));
    assert!(!tracked.iter().any(|p| p.contains("debug.log")));

    // Safe read-only global config query (nonexistent key returns Ok(None))
    let nonexistent = repo
        .runner()
        .global_config_get("pathfinder.nonexistent.testkey")
        .unwrap();
    assert!(nonexistent.is_none());
}
