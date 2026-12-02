use crate::common::write_and_commit;
use crate::setup_repo;
use pathfinder_core::FileFilterSettings;
use pathfinder_git::{
    CommitOptions, FileChangeKind, GitRepository, RepoOperationState, filter_files,
};
use std::fs;

#[test]
fn test_init_open_status_directory_tree_and_filters() {
    let (dir, repo) = setup_repo();
    write_and_commit(&repo, "src/main.rs", "fn main() {}\n", "initial commit");
    write_and_commit(&repo, "docs/readme.md", "# Pathfinder\n", "add docs");

    // Create staged, unstaged, untracked, ignored, and space/UTF-8 filenames
    fs::write(repo.root().join(".gitignore"), "*.log\n").unwrap();
    repo.stage_files(&[".gitignore".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "add gitignore".to_string(),
        ..Default::default()
    })
    .unwrap();

    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"hi\"); }\n",
    )
    .unwrap();
    fs::write(repo.root().join("src/new file.rs"), "// staged new\n").unwrap();
    repo.stage_files(&["src/new file.rs".to_string()]).unwrap();
    fs::write(repo.root().join("src/sub/türkçe.txt"), "untracked\n")
        .or_else(|_| {
            fs::create_dir_all(repo.root().join("src/sub")).unwrap();
            fs::write(repo.root().join("src/sub/türkçe.txt"), "untracked\n")
        })
        .unwrap();
    fs::write(repo.root().join("debug.log"), "ignored\n").unwrap();

    // Open from nested subdirectory must discover root
    let reopened = GitRepository::open(dir.path().join("src"), repo.runner().clone()).unwrap();
    assert_eq!(reopened.repo_name(), repo.repo_name());

    let snap = repo.status(true).unwrap();
    assert_eq!(snap.branch.head_name.as_deref(), Some("main"));
    assert_eq!(snap.operation, RepoOperationState::Normal);
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "src/main.rs" && e.worktree == FileChangeKind::Modified)
    );
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "src/new file.rs" && e.index == FileChangeKind::Added)
    );
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "src/sub/türkçe.txt" && e.is_untracked())
    );
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "debug.log" && e.is_ignored())
    );
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "docs/readme.md" && e.is_unchanged())
    );

    // Directory tree counts
    let tree = repo.directory_tree(&snap).unwrap();
    assert!(tree.changed_count >= 3);
    let src_node = tree.children.iter().find(|c| c.name == "src").unwrap();
    assert_eq!(src_node.rel_path, "src");
    assert_eq!(src_node.changed_count, 3);
    assert_eq!(src_node.staged_count, 1);

    // Working Tree file filters
    let mut filters = FileFilterSettings::default();
    let src_recursive = filter_files(&snap.entries, Some("src"), &filters, "");
    assert_eq!(src_recursive.len(), 3);

    filters.recursive_subdirectories = false;
    let src_direct = filter_files(&snap.entries, Some("src"), &filters, "");
    assert_eq!(src_direct.len(), 2);

    filters.recursive_subdirectories = true;
    filters.show_ignored = true;
    let ignored_search = filter_files(&snap.entries, None, &filters, "debug");
    assert_eq!(ignored_search.len(), 1);
    assert_eq!(ignored_search[0].path, "debug.log");

    // Output log recorded mutating commands
    assert!(!repo.runner().output_log().is_empty());
}

#[test]
fn test_discard_clean_ignore_assume_unchanged_skip_worktree_and_rm_cached() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "tracked.txt", "clean\n", "init");

    // Discard working-tree modification
    fs::write(repo.root().join("tracked.txt"), "dirty\n").unwrap();
    repo.discard_files(&["tracked.txt".to_string()]).unwrap();
    assert_eq!(
        fs::read_to_string(repo.root().join("tracked.txt")).unwrap(),
        "clean\n"
    );

    // Add ignore rule & verify ignored
    repo.add_ignore_rule("*.tmp", false).unwrap();
    fs::write(repo.root().join("scratch.tmp"), "temp").unwrap();
    let snap = repo.status(false).unwrap();
    assert!(
        snap.entries
            .iter()
            .any(|e| e.path == "scratch.tmp" && e.is_ignored())
    );

    // Clean untracked files
    fs::write(repo.root().join("junk.txt"), "junk").unwrap();
    repo.clean_working_tree(true, false).unwrap();
    assert!(!repo.root().join("junk.txt").exists());
    assert!(repo.root().join("scratch.tmp").exists());

    // Assume-unchanged hides local change until disabled
    repo.set_assume_unchanged(&["tracked.txt".to_string()], true)
        .unwrap();
    fs::write(repo.root().join("tracked.txt"), "hidden\n").unwrap();
    assert!(
        !repo
            .status(false)
            .unwrap()
            .entries
            .iter()
            .any(|e| e.path == "tracked.txt")
    );
    repo.set_assume_unchanged(&["tracked.txt".to_string()], false)
        .unwrap();
    assert!(
        repo.status(false)
            .unwrap()
            .entries
            .iter()
            .any(|e| e.path == "tracked.txt")
    );

    // Skip-worktree toggle
    repo.set_skip_worktree(&["tracked.txt".to_string()], true)
        .unwrap();
    repo.set_skip_worktree(&["tracked.txt".to_string()], false)
        .unwrap();

    // Remove from index keeps file on disk
    repo.remove_from_index(&["tracked.txt".to_string()])
        .unwrap();
    assert!(repo.root().join("tracked.txt").exists());
    let snap2 = repo.status(false).unwrap();
    assert!(
        snap2
            .entries
            .iter()
            .any(|e| e.path == "tracked.txt" && e.index == FileChangeKind::Deleted)
    );
}
