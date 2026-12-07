use crate::common::write_and_commit;
use pathfinder_git::{
    CloneOptions, FetchOptions, GitCommandSpec, GitRepository, OutputLog, PullMode, PullOptions,
    PushOptions, SystemGitRunner,
};
use tempfile::TempDir;

#[test]
fn test_branches_tags_and_bare_remote_fetch_pull_push_sync() {
    let bare_dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    runner
        .run(&GitCommandSpec::new(
            bare_dir.path(),
            ["init", "--bare", "-b", "main"],
        ))
        .unwrap();

    // Clone repo A
    let clone_a_parent = TempDir::new().unwrap();
    let repo_a_path = clone_a_parent.path().join("repo-a");
    let repo_a = GitRepository::clone_repo(
        &bare_dir.path().to_string_lossy(),
        &repo_a_path,
        &CloneOptions::default(),
        runner.clone(),
    )
    .unwrap();
    repo_a.config_set_local("user.name", "Alice").unwrap();
    repo_a
        .config_set_local("user.email", "alice@dev.test")
        .unwrap();
    repo_a.config_set_local("commit.gpgsign", "false").unwrap();

    write_and_commit(&repo_a, "README.md", "hello\n", "initial");
    repo_a
        .push(&PushOptions {
            remote: Some("origin".to_string()),
            refspec: Some("main".to_string()),
            set_upstream: true,
            ..Default::default()
        })
        .unwrap();

    // Tags (lightweight + annotated) & push tags
    repo_a
        .create_tag("v0.1.0", None, Some("First release"))
        .unwrap();
    repo_a.create_tag("light-tag", None, None).unwrap();
    let tags = repo_a.list_tags().unwrap();
    assert_eq!(tags.len(), 2);
    assert!(tags.iter().any(|t| t.name == "v0.1.0" && t.is_annotated));
    repo_a
        .push(&PushOptions {
            remote: Some("origin".to_string()),
            push_tags: true,
            ..Default::default()
        })
        .unwrap();

    // Clone repo B from bare remote
    let clone_b_parent = TempDir::new().unwrap();
    let repo_b = GitRepository::clone_repo(
        &bare_dir.path().to_string_lossy(),
        clone_b_parent.path().join("repo-b"),
        &CloneOptions::default(),
        runner,
    )
    .unwrap();
    repo_b.config_set_local("user.name", "Bob").unwrap();
    repo_b
        .config_set_local("user.email", "bob@dev.test")
        .unwrap();
    repo_b.config_set_local("commit.gpgsign", "false").unwrap();

    // Alice commits & pushes
    write_and_commit(&repo_a, "alice.txt", "from alice\n", "alice work");
    repo_a.push(&PushOptions::default()).unwrap();

    // Bob fetches and sees behind = 1
    repo_b
        .fetch(&FetchOptions {
            all: true,
            prune: true,
            tags: true,
            ..Default::default()
        })
        .unwrap();
    let bob_status = repo_b.status(false).unwrap();
    assert_eq!(bob_status.branch.behind, 1);

    // Bob makes local commit & syncs via rebase pull + push
    write_and_commit(&repo_b, "bob.txt", "from bob\n", "bob work");
    repo_b
        .sync(
            &PullOptions {
                mode: Some(PullMode::Rebase),
                ..Default::default()
            },
            &PushOptions::default(),
        )
        .unwrap();

    assert!(repo_b.root().join("alice.txt").exists());
    assert!(repo_b.root().join("bob.txt").exists());

    // Branch rename & delete + remote CRUD
    repo_b.create_branch("feat/temp", None, false).unwrap();
    repo_b.rename_branch("feat/temp", "feat/renamed").unwrap();
    assert!(
        repo_b
            .list_branches()
            .unwrap()
            .iter()
            .any(|b| b.name == "feat/renamed")
    );
    repo_b.delete_branch("feat/renamed", false).unwrap();

    // Unpushed/unmerged local branch: safe `-d` fails, force `-D` succeeds cleanly.
    repo_b.create_branch("feat/unpushed", None, true).unwrap();
    write_and_commit(&repo_b, "unpushed.txt", "wip\n", "unpushed work");
    repo_b.checkout("main").unwrap();
    assert!(repo_b.delete_branch("feat/unpushed", false).is_err());
    repo_b.delete_branch("feat/unpushed", true).unwrap();
    assert!(
        !repo_b
            .list_branches()
            .unwrap()
            .iter()
            .any(|b| b.name == "feat/unpushed")
    );

    repo_b
        .add_remote("mirror", &bare_dir.path().to_string_lossy())
        .unwrap();
    assert_eq!(repo_b.list_remotes().unwrap().len(), 2);
    repo_b.rename_remote("mirror", "backup").unwrap();
    repo_b.remove_remote("backup").unwrap();
    assert_eq!(repo_b.list_remotes().unwrap().len(), 1);
}
