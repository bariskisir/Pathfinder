use super::*;

pub(super) fn default_known_hosts_path() -> Option<PathBuf> {
    resolve_user_home().map(|home| home.join(".ssh").join("known_hosts"))
}

pub(crate) fn find_ssh_tool(runner: &SystemGitRunner, tool: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let exe_name = format!("{tool}.exe");

        if let Some(bundled) = git_for_windows_usr_bin(runner.git_executable()) {
            let candidate = bundled.join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        for root in
            [PathBuf::from(r"C:\Program Files\Git\usr\bin"), PathBuf::from(r"C:\Program Files (x86)\Git\usr\bin")]
        {
            let candidate = root.join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let candidate = PathBuf::from(local).join(r"Programs\Git\usr\bin").join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }

        let win_ssh = PathBuf::from(r"C:\Windows\System32\OpenSSH").join(&exe_name);
        if win_ssh.is_file() {
            return Some(win_ssh);
        }

        find_in_path(&exe_name)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = runner;
        if let Some(found) = find_in_path(tool) {
            return Some(found);
        }
        for dir in ["/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"] {
            let candidate = Path::new(dir).join(tool);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }
}

#[cfg(target_os = "windows")]
fn git_for_windows_usr_bin(git_exe: &Path) -> Option<PathBuf> {
    let resolved = if git_exe.is_absolute() { git_exe.to_path_buf() } else { find_in_path("git.exe")? };
    let parent = resolved.parent()?;

    let root = parent.parent()?;
    let usr_bin = root.join("usr").join("bin");
    if usr_bin.is_dir() {
        return Some(usr_bin);
    }

    let grand = root.parent()?;
    let grand_usr_bin = grand.join("usr").join("bin");
    grand_usr_bin.is_dir().then_some(grand_usr_bin)
}

fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub(super) fn run_tool_bounded(exe: &Path, args: &[&str], timeout: Duration) -> GitResult<ToolOutput> {
    let start = Instant::now();
    let mut cmd = Command::new(exe);
    cmd.args(args).env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn()?;
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let (status, stdout_bytes, stderr_bytes, timed_out) = std::thread::scope(|s| {
        let stdout_handle = s.spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut pipe) = stdout_pipe {
                let _ = pipe.read_to_end(&mut buf);
            }
            buf
        });
        let stderr_handle = s.spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut pipe) = stderr_pipe {
                let _ = pipe.read_to_end(&mut buf);
            }
            buf
        });

        let mut exited = None;
        let mut timed_out = false;
        loop {
            match child.try_wait() {
                Ok(Some(st)) => {
                    exited = Some(st);
                    break;
                }
                Ok(None) => {
                    if start.elapsed() >= timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        timed_out = true;
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(err) => return Err(GitError::Io(err)),
            }
        }

        let out_bytes = stdout_handle.join().unwrap_or_default();
        let err_bytes = stderr_handle.join().unwrap_or_default();
        Ok((exited, out_bytes, err_bytes, timed_out))
    })?;

    if timed_out {
        return Err(GitError::TimedOut {
            command: format!("{} {}", exe.display(), args.join(" ")),
            timeout_secs: timeout.as_secs(),
        });
    }

    Ok(ToolOutput {
        success: status.is_some_and(|s| s.success()),
        exit_code: status.and_then(|s| s.code()),
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
    })
}
