use super::*;

#[test]
fn bounded_runner_times_out_with_inherited_pipes() {
    #[cfg(windows)]
    let mut cmd = Command::new("cmd.exe");
    #[cfg(windows)]
    cmd.args(["/d", "/c", "ping -n 10 127.0.0.1 >nul"]);
    #[cfg(unix)]
    let mut cmd = Command::new("sh");
    #[cfg(unix)]
    cmd.args(["-c", "sleep 10 & wait"]);
    let start = Instant::now();
    let result = run_bounded(&mut cmd, None, Duration::from_millis(100), "test");
    assert!(matches!(result, Err(GitError::TimedOut { .. })));
    assert!(start.elapsed() < Duration::from_secs(4));
}
