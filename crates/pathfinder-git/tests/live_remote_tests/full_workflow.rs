use crate::peer_sync::verify_peer_sync_tags_and_cleanup;
use crate::{live_remote_url, unique_suffix};
use pathfinder_git::{
    CloneOptions, CommitOptions, GitCommandSpec, GitRepository, OutputLog, PushOptions,
    SystemGitRunner,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_live_bitbucket_clone_branch_push_fetch_pull_sync_tag_and_cleanup() {
    let Some(remote_url) = live_remote_url() else {
        eprintln!(
            "Skipping live remote test (set LIVE_TESTS=1 to run against Bitbucket testfinder)"
        );
        return;
    };

    let (runner, status) = SystemGitRunner::discover(None, OutputLog::new());
    assert!(status.is_available(), "system git must be available");

    // 1. Live ls-remote branch discovery
    let branches = GitRepository::list_remote_branches_for_url(&remote_url, &runner)
        .expect("live ls-remote --heads against testfinder must succeed");
    assert!(
        !branches.is_empty(),
        "testfinder remote must expose at least one branch"
    );

    // 2. Live Clone #1 into isolated temp dir
    let work = TempDir::new().unwrap();
    let dest1 = work.path().join("clone_one");
    let repo1 = GitRepository::clone_repo(
        &remote_url,
        &dest1,
        &CloneOptions::default(),
        runner.clone(),
    )
    .expect("live clone #1 from testfinder must succeed");
    repo1
        .config_set_local("user.name", "Pathfinder Live Test")
        .unwrap();
    repo1
        .config_set_local("user.email", "live-test@pathfinder.dev")
        .unwrap();

    // 3. Live test_remote_connection
    let head_count = repo1
        .test_remote_connection(&remote_url)
        .expect("live test_remote_connection must succeed");
    assert!(head_count >= 1);

    // 4. Create unique remote test branch, commit, push with set-upstream, then push_up_to_commit
    let suffix = unique_suffix();
    let test_branch = format!("pf-live-git-{suffix}");
    let test_tag = format!("pf-live-tag-{suffix}");
    repo1.create_branch(&test_branch, None, true).unwrap();

    fs::write(
        repo1.root().join(format!("live_{suffix}.txt")),
        format!("commit 1 at {suffix}\n"),
    )
    .unwrap();
    repo1.stage_all().unwrap();
    let c1 = repo1
        .commit(&CommitOptions {
            message: format!("test: live commit 1 ({suffix})"),
            ..Default::default()
        })
        .unwrap();

    repo1
        .push(&PushOptions {
            remote: Some("origin".into()),
            refspec: Some(test_branch.clone()),
            set_upstream: true,
            ..Default::default()
        })
        .expect("live push of test branch must succeed");

    // Make 2 more commits and push up to c2 first
    fs::write(
        repo1.root().join(format!("live_{suffix}.txt")),
        format!("commit 2 at {suffix}\n"),
    )
    .unwrap();
    repo1.stage_all().unwrap();
    let c2 = repo1
        .commit(&CommitOptions {
            message: format!("test: live commit 2 ({suffix})"),
            ..Default::default()
        })
        .unwrap();

    fs::write(
        repo1.root().join(format!("live_{suffix}.txt")),
        format!("commit 3 at {suffix}\n"),
    )
    .unwrap();
    repo1.stage_all().unwrap();
    let _c3 = repo1
        .commit(&CommitOptions {
            message: format!("test: live commit 3 ({suffix})"),
            ..Default::default()
        })
        .unwrap();

    repo1
        .push_up_to_commit("origin", &c2, &test_branch, false)
        .expect("live push_up_to_commit must succeed");

    // Verify remote tip equals c2 (not c3!)
    let remote_ref_out = runner
        .run(&GitCommandSpec::new(
            repo1.root(),
            ["ls-remote", "origin", &format!("refs/heads/{test_branch}")],
        ))
        .unwrap()
        .stdout_lossy();
    assert!(
        remote_ref_out.contains(&c2),
        "remote branch tip must equal c2 after push_up_to_commit, got: {remote_ref_out}"
    );

    verify_peer_sync_tags_and_cleanup(
        &runner,
        &remote_url,
        &repo1,
        work.path(),
        &test_branch,
        &test_tag,
        &c1,
        suffix,
    );
}
