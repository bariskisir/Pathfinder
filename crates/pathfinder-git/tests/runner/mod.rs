use pathfinder_git::{GitInstallationStatus, OutputLog, SystemGitRunner};
use std::path::PathBuf;

#[test]
fn probe_detects_missing_git_executable_cleanly() {
    let bogus = PathBuf::from("nonexistent_git_binary_pathfinder_test_9999");
    let (runner, status) = SystemGitRunner::discover(Some(bogus.clone()), OutputLog::new());
    assert!(!status.is_available());
    assert_eq!(runner.git_executable(), bogus.as_path());
    match status {
        GitInstallationStatus::Missing {
            configured,
            searched,
            install_hint,
        } => {
            assert_eq!(configured, Some(bogus));
            assert!(!searched.is_empty());
            assert!(!install_hint.is_empty());
        }
        _ => panic!("expected Missing status"),
    }
}

#[test]
fn probe_detects_system_git_installation() {
    let (_, status) = SystemGitRunner::discover(None, OutputLog::new());
    assert!(status.is_available(), "expected system git to be detected");
    assert!(status.version_display().to_lowercase().contains("git"));
}
