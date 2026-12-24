use crate::git::{CommitOptions, GitFlowConfig, SubmoduleStatusKind};
use crate::tests::git::common::write_and_commit;
use crate::tests::git::setup_repo;
use tempfile::TempDir;

#[test]
fn test_git_flow_feature_release_and_hotfix() {
    let (_dir, repo) = setup_repo();
    write_and_commit(&repo, "version.txt", "0.1.0\n", "initial");

    let cfg = GitFlowConfig::default();
    repo.git_flow_init(&cfg).unwrap();
    assert_eq!(repo.git_flow_config().unwrap(), Some(cfg));

    let feat_branch = repo.git_flow_start_feature("login").unwrap();
    assert_eq!(feat_branch, "feature/login");
    write_and_commit(&repo, "login.rs", "pub fn login() {}\n", "add login");
    repo.git_flow_finish_feature("login", true).unwrap();
    assert!(repo.root().join("login.rs").exists());
    assert!(!repo.list_branches().unwrap().iter().any(|b| b.name == "feature/login"));

    let rel_branch = repo.git_flow_start_release("0.2.0").unwrap();
    assert_eq!(rel_branch, "release/0.2.0");
    write_and_commit(&repo, "version.txt", "0.2.0\n", "bump 0.2.0");
    let tag = repo.git_flow_finish_release("0.2.0", Some("Release 0.2.0"), true).unwrap();
    assert_eq!(tag, "v0.2.0");
    assert!(repo.list_tags().unwrap().iter().any(|t| t.name == "v0.2.0"));

    let hf_branch = repo.git_flow_start_hotfix("0.2.1").unwrap();
    assert_eq!(hf_branch, "hotfix/0.2.1");
    write_and_commit(&repo, "version.txt", "0.2.1\n", "hotfix 0.2.1");
    let hf_tag = repo.git_flow_finish_hotfix("0.2.1", Some("Hotfix 0.2.1"), true).unwrap();
    assert_eq!(hf_tag, "v0.2.1");
    assert!(repo.list_tags().unwrap().iter().any(|t| t.name == "v0.2.1"));
}

#[test]
fn test_submodules_and_worktrees() {
    let (sub_dir, sub_repo) = setup_repo();
    write_and_commit(&sub_repo, "sub.txt", "hello sub\n", "sub initial");

    let (_main_dir, repo) = setup_repo();
    write_and_commit(&repo, "root.txt", "hello root\n", "root initial");

    repo.add_submodule(&sub_dir.path().to_string_lossy(), "libs/sub").unwrap();
    repo.commit(&CommitOptions { message: "add submodule".to_string(), ..Default::default() }).unwrap();

    let subs = repo.list_submodules().unwrap();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].path, "libs/sub");
    assert_eq!(subs[0].status, SubmoduleStatusKind::Clean);

    repo.sync_submodules(true).unwrap();
    repo.update_submodules(true, true).unwrap();
    repo.deinit_submodule("libs/sub", true).unwrap();

    let wt_parent = TempDir::new().unwrap();
    let wt_path = wt_parent.path().join("wt-feature");
    repo.add_worktree(&wt_path, "HEAD", Some("wt-branch")).unwrap();

    let wts = repo.list_worktrees().unwrap();
    assert_eq!(wts.len(), 2);
    assert!(wts.iter().any(|w| w.branch.as_deref() == Some("wt-branch")));

    repo.lock_worktree(&wt_path, Some("in use")).unwrap();
    let wts_locked = repo.list_worktrees().unwrap();
    assert!(wts_locked.iter().any(|w| w.is_locked));

    repo.unlock_worktree(&wt_path).unwrap();
    repo.remove_worktree(&wt_path, false).unwrap();
    repo.prune_worktrees().unwrap();
    assert_eq!(repo.list_worktrees().unwrap().len(), 1);
}

#[test]
fn recorded_submodules_cannot_enable_local_transport() {
    let (_sub, source) = setup_repo();
    write_and_commit(&source, "private.txt", "local only", "source");
    let (_root, repo) = setup_repo();
    write_and_commit(&repo, "root.txt", "root", "initial");
    repo.add_submodule(&source.root().to_string_lossy(), "libs/example").unwrap();
    repo.commit(&CommitOptions { message: "record local module".into(), ..Default::default() }).unwrap();
    let copy = TempDir::new().unwrap();
    repo.runner()
        .run(&crate::git::GitCommandSpec::new(
            copy.path(),
            ["clone", "--no-local", &repo.root().to_string_lossy(), "."],
        ))
        .unwrap();
    let cloned = crate::git::GitRepository::open(copy.path(), crate::git::SystemGitRunner::default()).unwrap();
    assert!(cloned.update_submodules(true, true).is_err());
    assert!(cloned.reset_submodules().is_err());
    assert!(!copy.path().join("libs/example/private.txt").exists());
}
