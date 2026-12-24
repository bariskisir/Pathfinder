use crate::git::error::{GitError, GitResult};
use std::io::{self, Read, Write};
use std::process::{Child, Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

fn drain(mut stream: impl Read + Send + 'static) -> JoinHandle<io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

fn terminate(child: &mut Child) {
    #[cfg(windows)]
    let mut kill = {
        use std::os::windows::process::CommandExt;
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let mut cmd = Command::new(std::path::PathBuf::from(root).join("System32").join("taskkill.exe"));
        cmd.creation_flags(0x0800_0000).args(["/F", "/T", "/PID", &child.id().to_string()]);
        cmd
    };
    #[cfg(unix)]
    let mut kill = {
        let mut cmd = Command::new("/bin/kill");
        cmd.args(["-KILL", "--", &format!("-{}", child.id())]);
        cmd
    };
    if let Ok(mut killer) = kill.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        let start = Instant::now();
        while matches!(killer.try_wait(), Ok(None)) && start.elapsed() < Duration::from_secs(1) {
            thread::sleep(Duration::from_millis(5));
        }
        let _ = killer.kill();
        let _ = killer.wait();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn collect<T>(handle: JoinHandle<io::Result<T>>) -> io::Result<T> {
    handle.join().map_err(|_| io::Error::other("Git pipe worker failed"))?
}

pub(super) fn run_bounded(
    cmd: &mut Command,
    input: Option<&[u8]>,
    timeout: Duration,
    label: &str,
) -> GitResult<Output> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let start = Instant::now();
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let (Some(out), Some(err)) = (child.stdout.take(), child.stderr.take()) else {
        terminate(&mut child);
        return Err(io::Error::other("Git output pipes unavailable").into());
    };
    let stdout = drain(out);
    let stderr = drain(err);
    let writer = child.stdin.take().zip(input).map(|(mut pipe, data)| {
        let bytes = data.to_vec();
        thread::spawn(move || pipe.write_all(&bytes))
    });
    loop {
        match child.try_wait() {
            Ok(Some(status))
                if stdout.is_finished()
                    && stderr.is_finished()
                    && writer.as_ref().is_none_or(JoinHandle::is_finished) =>
            {
                if let Some(writer) = writer {
                    let sent = collect(writer);
                    if status.success() {
                        sent?;
                    }
                }
                return Ok(Output { status, stdout: collect(stdout)?, stderr: collect(stderr)? });
            }
            Err(error) => {
                terminate(&mut child);
                return Err(error.into());
            }
            _ if start.elapsed() >= timeout => {
                terminate(&mut child);
                return Err(GitError::TimedOut { command: label.to_owned(), timeout_secs: timeout.as_secs() });
            }
            _ => thread::sleep(Duration::from_millis(5)),
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/git/process_timeout.rs"]
mod tests;
