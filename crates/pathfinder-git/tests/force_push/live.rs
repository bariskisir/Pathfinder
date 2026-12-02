use pathfinder_git::{
    CloneOptions, CommitOptions, GitCommandSpec, GitRepository, OutputLog, PushOptions,
    SystemGitRunner,
};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

pub fn runner() -> SystemGitRunner {
    SystemGitRunner::new(None, OutputLog::new())
}

pub fn configure_repo(repo: &GitRepository, name: &str, email: &str) {
    repo.config_set_local("user.name", name).unwrap();
    repo.config_set_local("user.email", email).unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();
}

pub fn bare_head_hash(bare: &Path, branch: &str) -> String {
    runner()
        .run(&GitCommandSpec::new(
            bare,
            ["rev-parse", &format!("refs/heads/{branch}")],
        ))
        .unwrap()
        .stdout_lossy()
        .trim()
        .to_string()
}

#[test]
fn test_live_bitbucket_force_with_lease_on_throwaway_branch() {
    let flag = std::env::var("LIVE_TESTS").unwrap_or_default();
    if !matches!(flag.trim(), "1" | "true" | "TRUE" | "yes" | "YES") {
        return;
    }
    let r = runner();
    let local_ref = Path::new(r"C:\Users\white\main\gitrepos\testfinder");
    let remote_url = GitRepository::open(local_ref, r.clone())
        .ok()
        .and_then(|repo| repo.list_remotes().ok())
        .and_then(|list| list.into_iter().find(|rm| rm.name == "origin"))
        .map(|rm| rm.fetch_url)
        .unwrap_or_else(|| "git@ssh.bitbucket.org:bariskisir/testfinder.git".to_string());

    let dir = TempDir::new().unwrap();
    let repo = GitRepository::clone_repo(
        &remote_url,
        dir.path().join("fp_live"),
        &CloneOptions::default(),
        r.clone(),
    )
    .unwrap();
    configure_repo(&repo, "Pathfinder Live Test", "live@pathfinder.dev");

    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let branch = format!("pf-live-fp-{ms}");
    repo.create_branch(&branch, None, true).unwrap();
    fs::write(repo.root().join(format!("fp_{ms}.txt")), "v1\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: format!("test: force-push base ({ms})"),
        ..Default::default()
    })
    .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some(branch.clone()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();

    fs::write(repo.root().join(format!("fp_{ms}.txt")), "v2-amended\n").unwrap();
    repo.stage_all().unwrap();
    let amended = repo
        .commit(&CommitOptions {
            message: format!("test: force-push amended ({ms})"),
            amend: true,
            ..Default::default()
        })
        .unwrap();

    let err = repo.push(&PushOptions::default()).unwrap_err();
    let detected = GitRepository::is_non_fast_forward_push_error(&err);
    let fwl_res = repo.push(&PushOptions {
        force_with_lease: true,
        ..Default::default()
    });
    let remote_out = r
        .run(&GitCommandSpec::new(
            repo.root(),
            ["ls-remote", "origin", &format!("refs/heads/{branch}")],
        ))
        .unwrap()
        .stdout_lossy();
    let _ = repo.delete_remote_branch("origin", &branch);

    assert!(detected, "live push rejection must be detected: {err}");
    fwl_res.expect("live force-with-lease push must succeed");
    assert!(remote_out.contains(&amended));
}
