use pathfinder_git::{
    CloneOptions, CommitOptions, FetchOptions, GitCommandSpec, GitRepository, PullMode,
    PullOptions, PushOptions, SystemGitRunner,
};
use std::fs;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn verify_peer_sync_tags_and_cleanup(
    runner: &SystemGitRunner,
    remote_url: &str,
    repo1: &GitRepository,
    work_dir: &Path,
    test_branch: &str,
    test_tag: &str,
    c1: &str,
    suffix: u128,
) {
    // 5. Live Clone #2 -> checkout test branch -> push a new commit -> fetch + pull (rebase) + sync in Clone #1
    let dest2 = work_dir.join("clone_two");
    let repo2 = GitRepository::clone_repo(
        remote_url,
        &dest2,
        &CloneOptions {
            branch: Some(test_branch.to_string()),
            ..Default::default()
        },
        runner.clone(),
    )
    .expect("live clone #2 on test branch must succeed");
    repo2
        .config_set_local("user.name", "Pathfinder Live Test 2")
        .unwrap();
    repo2
        .config_set_local("user.email", "live-test2@pathfinder.dev")
        .unwrap();

    fs::write(
        repo2.root().join(format!("peer_{suffix}.txt")),
        "from peer clone\n",
    )
    .unwrap();
    repo2.stage_all().unwrap();
    repo2
        .commit(&CommitOptions {
            message: format!("test: peer commit ({suffix})"),
            ..Default::default()
        })
        .unwrap();
    repo2
        .push(&PushOptions::default())
        .expect("peer push must succeed");

    // In clone #1: fetch, then sync (pull --rebase + push c3)
    repo1
        .fetch(&FetchOptions {
            all: true,
            prune: true,
            tags: true,
            ..Default::default()
        })
        .expect("live fetch must succeed");
    repo1
        .sync(
            &PullOptions {
                mode: Some(PullMode::Rebase),
                autostash: true,
                prune: true,
                ..Default::default()
            },
            &PushOptions::default(),
        )
        .expect("live sync (pull --rebase + push) must succeed");
    assert!(
        repo1.root().join(format!("peer_{suffix}.txt")).is_file(),
        "peer file must be present in clone #1 after live sync"
    );

    // 6. Live annotated tag push + remote delete
    repo1
        .create_tag(test_tag, Some(c1), Some("Live annotated tag"))
        .unwrap();
    repo1
        .push_tag("origin", test_tag)
        .expect("live push_tag must succeed");
    let tag_check = runner
        .run(&GitCommandSpec::new(
            repo1.root(),
            ["ls-remote", "--tags", "origin", test_tag],
        ))
        .unwrap()
        .stdout_lossy();
    assert!(tag_check.contains(test_tag));

    repo1
        .delete_remote_tag("origin", test_tag)
        .expect("live delete_remote_tag must succeed");

    // 7. Cleanup temporary test branch on Bitbucket so repo stays tidy
    repo1
        .delete_remote_branch("origin", test_branch)
        .expect("live cleanup delete_remote_branch must succeed");
}
