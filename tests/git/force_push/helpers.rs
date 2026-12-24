use crate::git::{GitCommandSpec, GitRepository, OutputLog, SystemGitRunner};
use std::path::Path;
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
        .run(&GitCommandSpec::new(bare, ["rev-parse", &format!("refs/heads/{branch}")]))
        .unwrap()
        .stdout_lossy()
        .trim()
        .to_string()
}
