use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{
    GitCommandSpec, LogQuery, PushOptions, StashSaveOptions, scan_git_repositories,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_file_ops_rename_delete_rollback_save_as_ignore_eol_stash_rename_and_scan_repos() {
    let (dir, repo) = make_repo();
    let c1 = write_and_commit(&repo, "src/orig.rs", "fn v1() {}\n", "v1");
    write_and_commit(&repo, "src/orig.rs", "fn v2() {}\n", "v2");

    // 1. Rollback file to c1 & Save file from c1 to arbitrary path
    repo.checkout_file_at_commit(&c1, "src/orig.rs").unwrap();
    assert_eq!(
        fs::read_to_string(repo.root().join("src/orig.rs"))
            .unwrap()
            .replace("\r\n", "\n"),
        "fn v1() {}\n"
    );
    let exported = dir.path().join("exported_v1.rs");
    repo.save_file_at_commit(&c1, "src/orig.rs", &exported)
        .unwrap();
    assert_eq!(
        fs::read_to_string(&exported).unwrap().replace("\r\n", "\n"),
        "fn v1() {}\n"
    );
    fs::remove_file(&exported).unwrap();

    // 2. Rename tracked file & untracked file
    repo.rename_file("src/orig.rs", "src/moved/renamed.rs")
        .unwrap();
    assert!(!repo.root().join("src/orig.rs").exists());
    assert!(repo.root().join("src/moved/renamed.rs").exists());

    fs::write(repo.root().join("untracked_a.txt"), "u\n").unwrap();
    repo.rename_file("untracked_a.txt", "untracked_b.txt")
        .unwrap();
    assert!(repo.root().join("untracked_b.txt").exists());

    // 3. Delete tracked + untracked files
    repo.delete_files(&[
        "src/moved/renamed.rs".to_string(),
        "untracked_b.txt".to_string(),
    ])
    .unwrap();
    assert!(!repo.root().join("src/moved/renamed.rs").exists());
    assert!(!repo.root().join("untracked_b.txt").exists());

    // 4. Edit .gitignore & .git/info/exclude directly
    repo.write_ignore_file("*.bak\nbuild/\n", false).unwrap();
    assert_eq!(repo.read_ignore_file(false).unwrap(), "*.bak\nbuild/\n");
    repo.write_ignore_file("local_secret.txt\n", true).unwrap();
    assert_eq!(repo.read_ignore_file(true).unwrap(), "local_secret.txt\n");

    // 5. EOL detection (LF, CRLF, Mixed, Binary)
    fs::write(repo.root().join("lf.txt"), "a\nb\n").unwrap();
    fs::write(repo.root().join("crlf.txt"), "a\r\nb\r\n").unwrap();
    fs::write(repo.root().join("mixed.txt"), "a\r\nb\n").unwrap();
    fs::write(repo.root().join("bin.dat"), b"\x89PNG\r\n\x1a\n\x00\x00").unwrap();
    assert_eq!(repo.detect_file_eol("lf.txt"), Some("LF"));
    assert_eq!(repo.detect_file_eol("crlf.txt"), Some("CRLF"));
    assert_eq!(repo.detect_file_eol("mixed.txt"), Some("Mixed"));
    assert_eq!(repo.detect_file_eol("bin.dat"), None);

    // 6. Rename stash preserves exact stashed content
    repo.save_stash(&StashSaveOptions {
        message: Some("old stash name".into()),
        include_untracked: true,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();
    repo.rename_stash("stash@{0}", "renamed stash description")
        .unwrap();
    let stashes = repo.list_stashes().unwrap();
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].message.contains("renamed stash description"));
    repo.pop_stash("stash@{0}").unwrap();
    assert!(repo.root().join("lf.txt").exists());

    // 7. Unset upstream cleanly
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
    assert!(
        repo.list_branches()
            .unwrap()
            .iter()
            .any(|b| b.name == "main" && b.upstream.is_some())
    );
    repo.unset_upstream("main").unwrap();
    assert!(
        repo.list_branches()
            .unwrap()
            .iter()
            .any(|b| b.name == "main" && b.upstream.is_none())
    );

    // 8. LogQuery date_order & single-branch ref filter
    let dated = repo
        .log(&LogQuery {
            all_refs: false,
            branch_or_ref: Some("main".into()),
            date_order: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(dated.len(), 2);

    // 9. scan_git_repositories finds nested Git repos while skipping node_modules
    let scan_root = TempDir::new().unwrap();
    let r1 = scan_root.path().join("team/app1");
    let r2 = scan_root.path().join("libs/core");
    let skipped = scan_root.path().join("team/node_modules/pkg");
    fs::create_dir_all(r1.join(".git")).unwrap();
    fs::create_dir_all(r2.join(".git")).unwrap();
    fs::create_dir_all(skipped.join(".git")).unwrap();
    let found = scan_git_repositories(scan_root.path(), 4);
    assert_eq!(found.len(), 2);
    assert!(found.contains(&r1));
    assert!(found.contains(&r2));
    assert!(!found.contains(&skipped));
}
