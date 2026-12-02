use pathfinder_git::{CommitOptions, GitRepository, OutputLog, SystemGitRunner};
use std::fs;
use tempfile::TempDir;

pub fn init_test_repo(disable_autocrlf: bool) -> (TempDir, GitRepository) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let repo = GitRepository::init(dir.path(), Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "Pathfinder Tester")
        .unwrap();
    repo.config_set_local("user.email", "tester@pathfinder.dev")
        .unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    if disable_autocrlf {
        repo.config_set_local("core.autocrlf", "false").unwrap();
    }
    (dir, repo)
}

pub fn write_and_commit(repo: &GitRepository, rel_path: &str, content: &str, msg: &str) -> String {
    let full = repo.root().join(rel_path);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&full, content).unwrap();
    repo.stage_files(&[rel_path.to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: msg.to_string(),
        ..Default::default()
    })
    .unwrap()
}
