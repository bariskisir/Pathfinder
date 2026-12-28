use crate::tests::git::common::{init_test_repo, write_and_commit};
use std::fs;

#[test]
fn literal_file_selection_preserves_neighbors() {
    let (_dir, repo) = init_test_repo(true);
    let selected = "a[1].txt";
    let other = "a1.txt";
    write_and_commit(&repo, selected, "base", "selected");
    write_and_commit(&repo, other, "base", "neighbor");
    for path in [selected, other] {
        fs::write(repo.root().join(path), "draft").unwrap();
    }
    let paths = [selected.to_owned()];
    repo.stage_files(&paths).unwrap();
    assert_eq!(repo.read_index_editor_contents(other).unwrap().1.as_deref(), Some("base"));
    repo.stage_files(&[other.to_owned()]).unwrap();
    repo.unstage_files(&paths).unwrap();
    repo.discard_files(&paths).unwrap();
    repo.discard_files_to_head(&paths).unwrap();
    assert_eq!(fs::read_to_string(repo.root().join(selected)).unwrap(), "base");
    repo.delete_files(&paths).unwrap();
    let (head, index, work) = repo.read_index_editor_contents(other).unwrap();
    assert_eq!(head.as_deref(), Some("base"));
    assert_eq!(index.as_deref(), Some("draft"));
    assert_eq!(work, index);
}

#[test]
fn line_endings_preserve_partial_stage() {
    let (_dir, repo) = init_test_repo(true);
    repo.config_set_local("core.eol", "lf").unwrap();
    let name = "notes";
    write_and_commit(&repo, name, "base\n", "base");
    fs::write(repo.root().join(name), "staged\n").unwrap();
    repo.stage_files(&[name.into()]).unwrap();
    fs::write(repo.root().join(name), "staged\r\ndraft\r\n").unwrap();
    assert_eq!(repo.fix_line_endings(&[name.into()]).unwrap(), 1);
    let (head, index, work) = repo.read_index_editor_contents(name).unwrap();
    assert_eq!(head.as_deref(), Some("base\n"));
    assert_eq!(index.as_deref(), Some("staged\n"));
    assert_eq!(work.as_deref(), Some("staged\ndraft\n"));
}

#[test]
fn rename_preserves_other_files_and_stays_in_repo() {
    let (_dir, repo) = init_test_repo(true);
    write_and_commit(&repo, "file.txt", "base", "base");
    let tmp = repo.root().join("file.txt.pf_case_tmp");
    fs::write(&tmp, "keep").unwrap();
    repo.fix_case_change("file.txt", "File.txt").unwrap();
    assert_eq!(fs::read_to_string(&tmp).unwrap(), "keep");
    assert_eq!(repo.read_index_editor_contents("File.txt").unwrap().1.as_deref(), Some("base"));
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("escape");
    let source = "file.txt.pf_case_tmp";
    assert!(repo.rename_file(source, target.to_str().unwrap()).is_err());
    assert!(repo.rename_file(source, "../escape").is_err());
    assert!(repo.rename_file(source, ".git/config").is_err());
    assert!(repo.rename_file(source, "File.txt").is_err());
    assert!(!target.exists());
    assert_eq!(fs::read_to_string(tmp).unwrap(), "keep");
}

#[test]
fn clean_requires_current_preview_and_respects_ignored_files() {
    let (_dir, repo) = init_test_repo(true);
    write_and_commit(&repo, ".gitignore", "*.tmp\n", "ignore");
    let root = repo.root();
    fs::create_dir_all(root.join("folder/sub")).unwrap();
    fs::write(root.join("folder/sub/a[1]"), "old").unwrap();
    fs::write(root.join("folder/sub/keep.tmp"), "keep").unwrap();
    assert!(repo.clean_preview(false, crate::git::CleanScope::Untracked).unwrap().is_empty());
    let preview = repo.clean_preview(true, crate::git::CleanScope::Untracked).unwrap();
    assert!(preview.iter().any(|path| path == "folder/sub/a[1]"));
    fs::write(root.join("folder/sub/a1"), "new").unwrap();
    assert!(!repo.clean_working_tree(true, crate::git::CleanScope::Untracked, &preview).unwrap());
    assert!(root.join("folder/sub/a[1]").exists());
    assert!(root.join("folder/sub/a1").exists());
    let preview = repo.clean_preview(true, crate::git::CleanScope::Untracked).unwrap();
    assert!(repo.clean_working_tree(true, crate::git::CleanScope::Untracked, &preview).unwrap());
    assert!(root.join("folder/sub/keep.tmp").exists());
    assert!(!root.join("folder/sub/a1").exists());
    fs::write(root.join("folder/untracked"), "keep").unwrap();
    let ignored = repo.clean_preview(true, crate::git::CleanScope::Ignored).unwrap();
    assert!(ignored.iter().any(|path| path == "folder/sub/keep.tmp"));
    assert!(repo.clean_working_tree(true, crate::git::CleanScope::Ignored, &ignored).unwrap());
    assert!(root.join("folder/untracked").exists());
    assert!(!root.join("folder/sub/keep.tmp").exists());
    let preview = repo.clean_preview(true, crate::git::CleanScope::Both).unwrap();
    assert!(repo.clean_working_tree(true, crate::git::CleanScope::Both, &preview).unwrap());
    assert!(!root.join("folder").exists());
    assert!(root.join(".gitignore").exists());
}

#[test]
fn revert_continues_remaining_commits_after_conflict() {
    let (_dir, repo) = init_test_repo(true);
    write_and_commit(&repo, "a", "base\n", "base");
    let first = write_and_commit(&repo, "b", "other\n", "first");
    let second = write_and_commit(&repo, "a", "second\n", "second");
    write_and_commit(&repo, "a", "third\n", "third");
    assert!(repo.revert_commits(&[second, first], false, None).is_err());
    assert!(repo.root().join("b").exists());
    fs::write(repo.root().join("a"), "resolved\n").unwrap();
    repo.stage_files(&["a".into()]).unwrap();
    repo.revert_continue().unwrap();
    assert!(!repo.root().join("b").exists());
    assert!(repo.status(false).unwrap().entries.is_empty());
    assert_eq!(repo.read_index_editor_contents("a").unwrap().0.as_deref(), Some("resolved\n"));
}

#[test]
fn stash_only_selected_literal_untracked_path() {
    let (_dir, repo) = init_test_repo(true);
    write_and_commit(&repo, "base", "base", "base");
    let selected = repo.root().join("a[1].txt");
    let other = repo.root().join("a1.txt");
    fs::write(&selected, "selected").unwrap();
    fs::write(&other, "other").unwrap();
    repo.save_stash(&crate::git::StashSaveOptions {
        message: None,
        include_untracked: true,
        keep_index: false,
        paths: vec!["a[1].txt".into()],
    })
    .unwrap();
    assert!(!selected.exists());
    assert_eq!(fs::read_to_string(&other).unwrap(), "other");
    repo.pop_stash("stash@{0}").unwrap();
    assert_eq!(fs::read_to_string(selected).unwrap(), "selected");
    assert_eq!(fs::read_to_string(other).unwrap(), "other");
}
