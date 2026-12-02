#[path = "live_remote_tests/full_workflow.rs"]
mod full_workflow;
#[path = "live_remote_tests/peer_sync.rs"]
mod peer_sync;

use pathfinder_git::{CloneOptions, GitRepository, LogQuery, OutputLog, SystemGitRunner};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

/// Resolves the live remote test URL when `LIVE_TESTS=1` is set in the environment.
/// Prefers the configured `origin` remote of `C:\Users\white\main\gitrepos\testfinder`
/// (with fallback to `git@ssh.bitbucket.org:bariskisir/testfinder.git`).
pub(crate) fn live_remote_url() -> Option<String> {
    let flag = std::env::var("LIVE_TESTS").unwrap_or_default();
    if !matches!(flag.trim(), "1" | "true" | "TRUE" | "yes" | "YES") {
        return None;
    }
    let (runner, status) = SystemGitRunner::discover(None, OutputLog::new());
    if !status.is_available() {
        return None;
    }
    let local_ref = Path::new(r"C:\Users\white\main\gitrepos\testfinder");
    if local_ref.is_dir()
        && let Ok(repo) = GitRepository::open(local_ref, runner)
        && let Ok(remotes) = repo.list_remotes()
        && let Some(origin) = remotes.into_iter().find(|r| r.name == "origin")
        && !origin.fetch_url.trim().is_empty()
    {
        return Some(origin.fetch_url);
    }
    Some("git@ssh.bitbucket.org:bariskisir/testfinder.git".to_string())
}

pub(crate) fn unique_suffix() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

#[test]
fn test_live_bitbucket_shallow_and_single_branch_clone() {
    let Some(remote_url) = live_remote_url() else {
        return;
    };
    let (runner, status) = SystemGitRunner::discover(None, OutputLog::new());
    assert!(status.is_available());

    let work = TempDir::new().unwrap();
    let dest = work.path().join("shallow_testfinder");
    let repo = GitRepository::clone_repo(
        &remote_url,
        &dest,
        &CloneOptions {
            branch: None,
            depth: Some(1),
            recursive_submodules: true,
            fetch_all_heads_and_tags: false,
            partial_blob_limit: None,
        },
        runner,
    )
    .expect("live shallow clone from testfinder must succeed");

    let (commits, _) = repo
        .log_page(
            &LogQuery {
                all_refs: true,
                ..Default::default()
            },
            100,
        )
        .unwrap();
    assert_eq!(
        commits.len(),
        1,
        "shallow depth=1 clone must contain 1 commit"
    );
}
