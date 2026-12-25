use crate::git::{CloneOptions, CommitOptions, GitCommandSpec, GitError, GitRepository, SystemGitRunner};
use crate::review::{
    PullRequestFile, ReviewError, ReviewProviderKind, default_api_base, detect_review_target, parse_pr_file_patch,
    pr_local_branch_name,
};
use tempfile::TempDir;

#[test]
fn detects_github_ssh_https_and_rejects_unimplemented_providers() {
    let ssh = detect_review_target("origin", "git@github.com:octocat/hello-world.git", None, None).unwrap();
    assert_eq!(ssh.provider, ReviewProviderKind::GitHub);
    assert_eq!(ssh.host, "github.com");
    assert_eq!(ssh.api_base_url, "https://api.github.com");
    assert_eq!(ssh.project_path, "octocat/hello-world");
    assert_eq!(ssh.remote_name, "origin");

    let https =
        detect_review_target("upstream", "https://github.enterprise.local/team/repo.git", None, None).unwrap();
    assert_eq!(https.provider, ReviewProviderKind::GitHub);
    assert_eq!(https.api_base_url, "https://github.enterprise.local/api/v3");

    let gl = detect_review_target("origin", "https://gitlab.com/org/proj.git", None, None);
    assert!(matches!(gl, Err(ReviewError::UnsupportedProvider(_))));

    let bb = detect_review_target("origin", "git@bitbucket.org:org/repo.git", None, None);
    assert!(matches!(bb, Err(ReviewError::UnsupportedProvider(_))));

    let override_custom = detect_review_target(
        "origin",
        "https://git.corp.local/org/app.git",
        Some(ReviewProviderKind::GitHub),
        Some("https://git.corp.local/api/v3/"),
    )
    .unwrap();
    assert_eq!(override_custom.api_base_url, "https://git.corp.local/api/v3");
    assert_eq!(default_api_base(ReviewProviderKind::GitHub, "github.com"), "https://api.github.com");
}

#[test]
fn pr_local_branch_name_formats_and_sanitizes_user_and_branch() {
    assert_eq!(pr_local_branch_name("alice", "feature/login"), "pr/alice/feature/login");
    assert_eq!(pr_local_branch_name("alice..", "fix bug..1.lock"), "pr/alice/fix-bug.1");
    assert_eq!(pr_local_branch_name("", "main"), "pr/unknown/main");
    assert_eq!(pr_local_branch_name("bob", "///"), "pr/bob/pr-head");
}

#[test]
fn parses_pr_file_patch_into_file_diff_with_line_numbers() {
    let file = PullRequestFile {
        filename: "src/lib.rs".to_string(),
        previous_filename: None,
        status: "modified".to_string(),
        additions: 1,
        deletions: 1,
        changes: 2,
        patch: Some("@@ -10,3 +10,3 @@ fn demo()\n keep\n-old\n+new\n".to_string()),
        blob_url: None,
    };
    let diff = parse_pr_file_patch(&file).expect("patch must parse");
    assert_eq!(diff.new_path, "src/lib.rs");
    assert_eq!(diff.additions, 1);
    assert_eq!(diff.deletions, 1);
    assert_eq!(diff.hunks.len(), 1);
    assert_eq!(diff.hunks[0].lines[1].old_lineno, Some(11));
    assert_eq!(diff.hunks[0].lines[2].new_lineno, Some(11));
}

#[test]
fn fetches_checks_out_pr_branch_updates_worktree_and_cleans_up() {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::default();
    let bare_path = dir.path().join("remote.git");
    runner
        .run(&GitCommandSpec::new(
            dir.path(),
            ["init", "--bare", "--initial-branch=main", bare_path.to_str().unwrap()],
        ))
        .unwrap();

    let seed_path = dir.path().join("seed");
    let seed = GitRepository::init(&seed_path, Some("main"), runner.clone()).unwrap();
    seed.config_set_local("user.name", "Seed").unwrap();
    seed.config_set_local("user.email", "seed@example.com").unwrap();
    seed.config_set_local("core.autocrlf", "false").unwrap();
    std::fs::write(seed_path.join("app.txt"), "base\n").unwrap();
    seed.stage_all().unwrap();
    let base_sha = seed.commit(&CommitOptions { message: "base".into(), ..Default::default() }).unwrap();

    seed.create_branch("feature-x", Some(&base_sha), true).unwrap();
    std::fs::write(seed_path.join("app.txt"), "pr v1\n").unwrap();
    seed.stage_all().unwrap();
    let pr_v1 = seed.commit(&CommitOptions { message: "pr v1".into(), ..Default::default() }).unwrap();

    let bare_str = bare_path.to_str().unwrap();
    runner.run(&GitCommandSpec::new(&seed_path, ["push", bare_str, "main:refs/heads/main"])).unwrap();
    runner
        .run(&GitCommandSpec::new(&seed_path, ["push", bare_str, &format!("{pr_v1}:refs/pull/42/head")]))
        .unwrap();

    let clone_path = dir.path().join("local");
    let local =
        GitRepository::clone_repo(bare_str, &clone_path, &CloneOptions::default(), runner.clone()).unwrap();
    local.config_set_local("user.name", "Reviewer").unwrap();
    local.config_set_local("user.email", "rev@example.com").unwrap();
    local.config_set_local("core.autocrlf", "false").unwrap();

    std::fs::write(clone_path.join("app.txt"), "dirty tracked change\n").unwrap();
    let dirty_err = local.fetch_and_checkout_pull_request("origin", 42, "pr/octocat/feature-x");
    assert!(matches!(dirty_err, Err(GitError::InvalidInput(_))));

    let wt_path = dir.path().join("local-pr-42");
    local.add_pull_request_worktree("origin", 42, "pr/octocat/feature-x", &wt_path).unwrap();
    assert_eq!(std::fs::read_to_string(wt_path.join("app.txt")).unwrap().replace("\r\n", "\n"), "pr v1\n");
    local.remove_worktree(&wt_path, true).unwrap();
    local.delete_branch("pr/octocat/feature-x", true).unwrap();

    runner.run(&GitCommandSpec::new(&clone_path, ["checkout", "--", "app.txt"])).unwrap();
    local.fetch_and_checkout_pull_request("origin", 42, "pr/octocat/feature-x").unwrap();
    assert_eq!(std::fs::read_to_string(clone_path.join("app.txt")).unwrap().replace("\r\n", "\n"), "pr v1\n");

    std::fs::write(seed_path.join("app.txt"), "pr v2\n").unwrap();
    seed.stage_all().unwrap();
    let pr_v2 = seed.commit(&CommitOptions { message: "pr v2".into(), ..Default::default() }).unwrap();
    runner
        .run(&GitCommandSpec::new(&seed_path, ["push", bare_str, &format!("+{pr_v2}:refs/pull/42/head")]))
        .unwrap();

    local.fetch_and_checkout_pull_request("origin", 42, "pr/octocat/feature-x").unwrap();
    assert_eq!(std::fs::read_to_string(clone_path.join("app.txt")).unwrap().replace("\r\n", "\n"), "pr v2\n");

    local.cleanup_pull_request_branch("pr/octocat/feature-x", "main").unwrap();
    assert_eq!(std::fs::read_to_string(clone_path.join("app.txt")).unwrap().replace("\r\n", "\n"), "base\n");
    assert!(!local.list_branches().unwrap().iter().any(|b| b.name == "pr/octocat/feature-x"));
}
