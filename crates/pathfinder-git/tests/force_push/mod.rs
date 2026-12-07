mod live;

use live::bare_head_hash;
use live::configure_repo;
use live::runner;
use pathfinder_git::CloneOptions;
use pathfinder_git::CommitOptions;
use pathfinder_git::FetchOptions;
use pathfinder_git::GitCommandSpec;
use pathfinder_git::GitRepository;
use pathfinder_git::PushOptions;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

fn setup_bare_and_two_clones() -> (TempDir, GitRepository, GitRepository, PathBuf) {
    let dir = TempDir::new().unwrap();
    let r = runner();
    let bare = dir.path().join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    r.run(&GitCommandSpec::new(
        &bare,
        ["init", "--bare", "-b", "main"],
    ))
    .unwrap();

    let c1_path = dir.path().join("clone_a");
    let repo_a = GitRepository::init(&c1_path, Some("main"), r.clone()).unwrap();
    configure_repo(&repo_a, "Author A", "a@pathfinder.dev");
    repo_a.add_remote("origin", bare.to_str().unwrap()).unwrap();

    fs::write(c1_path.join("file.txt"), "v1\n").unwrap();
    repo_a.stage_all().unwrap();
    repo_a
        .commit(&CommitOptions {
            message: "initial".into(),
            ..Default::default()
        })
        .unwrap();
    repo_a
        .push(&PushOptions {
            remote: Some("origin".into()),
            refspec: Some("main".into()),
            set_upstream: true,
            ..Default::default()
        })
        .unwrap();

    let c2_path = dir.path().join("clone_b");
    let repo_b = GitRepository::clone_repo(
        bare.to_str().unwrap(),
        &c2_path,
        &CloneOptions {
            branch: Some("main".into()),
            ..Default::default()
        },
        r,
    )
    .unwrap();
    configure_repo(&repo_b, "Author B", "b@pathfinder.dev");
    (dir, repo_a, repo_b, bare)
}

#[test]
fn test_non_fast_forward_stderr_detection_patterns() {
    assert!(GitRepository::is_non_fast_forward_stderr(
        "To /tmp/remote.git\n ! [rejected] main -> main (non-fast-forward)\nerror: failed to push some refs"
    ));
    assert!(GitRepository::is_non_fast_forward_stderr(
        "To /tmp/remote.git\n ! [rejected] main -> main (fetch first)\nhint: Updates were rejected because the remote contains work"
    ));
    assert!(GitRepository::is_non_fast_forward_stderr(
        "To /tmp/remote.git\n ! [rejected] main -> main (stale info)\nerror: failed to push some refs"
    ));
    assert!(GitRepository::is_non_fast_forward_stderr(
        "hint: Updates were rejected because the tip of your current branch is behind"
    ));
    assert!(!GitRepository::is_non_fast_forward_stderr(
        " ! [remote rejected] main -> main (pre-receive hook declined)"
    ));
    assert!(!GitRepository::is_non_fast_forward_stderr(
        " ! [rejected] v1.0 -> v1.0 (already exists)"
    ));
    assert!(!GitRepository::is_non_fast_forward_stderr(
        "fatal: Could not read from remote repository."
    ));
}

#[test]
fn test_amend_rejected_then_force_with_lease_succeeds() {
    let (_dir, repo_a, _repo_b, bare) = setup_bare_and_two_clones();
    let orig_remote = bare_head_hash(&bare, "main");

    fs::write(repo_a.root().join("file.txt"), "v1-amended\n").unwrap();
    repo_a.stage_all().unwrap();
    let amended = repo_a
        .commit(&CommitOptions {
            message: "initial (amended)".into(),
            amend: true,
            ..Default::default()
        })
        .unwrap();
    assert_ne!(amended, orig_remote);

    let err = repo_a
        .push(&PushOptions::default())
        .expect_err("normal push after amend must be rejected");
    assert!(
        GitRepository::is_non_fast_forward_push_error(&err),
        "expected non-fast-forward detection on real git stderr, got: {err}"
    );
    assert_eq!(bare_head_hash(&bare, "main"), orig_remote);

    repo_a
        .push(&PushOptions {
            force_with_lease: true,
            ..Default::default()
        })
        .expect("force-with-lease push after amend must succeed");
    assert_eq!(bare_head_hash(&bare, "main"), amended);
}

#[test]
fn test_diverged_peer_commit_rejected_and_lease_protects_until_fetch() {
    let (_dir, repo_a, repo_b, bare) = setup_bare_and_two_clones();

    fs::write(repo_b.root().join("peer.txt"), "peer work\n").unwrap();
    repo_b.stage_all().unwrap();
    let peer_hash = repo_b
        .commit(&CommitOptions {
            message: "peer commit".into(),
            ..Default::default()
        })
        .unwrap();
    repo_b.push(&PushOptions::default()).unwrap();

    fs::write(repo_a.root().join("local.txt"), "local work\n").unwrap();
    repo_a.stage_all().unwrap();
    let local_hash = repo_a
        .commit(&CommitOptions {
            message: "local diverged commit".into(),
            ..Default::default()
        })
        .unwrap();

    let normal_err = repo_a.push(&PushOptions::default()).unwrap_err();
    assert!(GitRepository::is_non_fast_forward_push_error(&normal_err));

    let stale_err = repo_a
        .push(&PushOptions {
            force_with_lease: true,
            ..Default::default()
        })
        .expect_err("force-with-lease must refuse overwriting unfetched peer commit");
    assert!(GitRepository::is_non_fast_forward_push_error(&stale_err));
    assert_eq!(bare_head_hash(&bare, "main"), peer_hash);

    repo_a
        .fetch(&FetchOptions {
            all: true,
            ..Default::default()
        })
        .unwrap();
    repo_a
        .push(&PushOptions {
            force_with_lease: true,
            ..Default::default()
        })
        .expect("force-with-lease succeeds once remote-tracking ref is fetched");
    assert_eq!(bare_head_hash(&bare, "main"), local_hash);
}
