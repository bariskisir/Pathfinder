use super::launcher::open_in_terminal;
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
fn clean_win(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('/', "\\");
    raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string()
}

/// Opens a file with the OS default associated application without shell interpolation.
pub fn open_file_default(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let clean = clean_win(path);
        // Invoke ShellExecute directly via rundll32 rather than `cmd.exe /C start` so
        // `&`, `|`, `^`, and `%VAR%` characters in file paths are never interpreted by cmd.exe.
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &clean])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Command::new("xdg-open").arg(path).spawn()?;
        Ok(())
    }
}

/// Reveals a file or folder in the OS file manager, highlighting it in its parent directory.
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = clean_win(path);
        Command::new("explorer")
            .arg("/select,")
            .arg(&clean)
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg("-R").arg(path).spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let parent = path.parent().unwrap_or(path);
        super::launcher::open_in_file_manager(parent)
    }
}

/// Opens a directory or file in Visual Studio Code (`code` / `code.cmd`).
pub fn open_in_vscode(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let clean = clean_win(path);
        for cmd_name in ["code.cmd", "code"] {
            if Command::new(cmd_name)
                .arg(&clean)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
        let mut candidates = Vec::new();
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            candidates.push(
                Path::new(&local_app)
                    .join("Programs")
                    .join("Microsoft VS Code")
                    .join("bin")
                    .join("code.cmd"),
            );
            candidates.push(
                Path::new(&local_app)
                    .join("Programs")
                    .join("Microsoft VS Code")
                    .join("Code.exe"),
            );
        }
        candidates
            .push(Path::new(r"C:\Program Files\Microsoft VS Code\bin\code.cmd").to_path_buf());
        candidates.push(Path::new(r"C:\Program Files\Microsoft VS Code\Code.exe").to_path_buf());
        for cand in candidates {
            if cand.exists() {
                let mut cmd = Command::new(&cand);
                cmd.arg(&clean);
                if cand
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd"))
                {
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "VS Code (`code`) was not found in PATH or standard install locations",
        ))
    }

    #[cfg(target_os = "macos")]
    {
        if Command::new("code").arg(path).spawn().is_ok() {
            return Ok(());
        }
        Command::new("open")
            .args(["-a", "Visual Studio Code"])
            .arg(path)
            .spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Command::new("code").arg(path).spawn()?;
        Ok(())
    }
}

/// Opens a PowerShell session rooted at `dir` (falls back to system terminal on non-Windows).
pub fn open_in_powershell(dir: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = clean_win(dir);
        if Command::new("pwsh.exe")
            .args(["-NoExit", "-WorkingDirectory", &clean])
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
        Command::new("powershell.exe")
            .current_dir(&clean)
            .arg("-NoExit")
            .spawn()?;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        open_in_terminal(dir)
    }
}

/// Opens Git Bash rooted at `dir`, locating `git-bash.exe` / `bash.exe` beside `git_exe`.
pub fn open_in_git_bash(dir: &Path, git_exe: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = clean_win(dir);
        let mut candidates = Vec::new();
        if let Some(bin_dir) = git_exe.parent() {
            if let Some(git_root) = bin_dir.parent() {
                candidates.push(git_root.join("git-bash.exe"));
                candidates.push(git_root.join("bin").join("bash.exe"));
            }
            candidates.push(bin_dir.join("bash.exe"));
        }
        candidates.push(Path::new(r"C:\Program Files\Git\git-bash.exe").to_path_buf());
        candidates.push(Path::new(r"C:\Program Files (x86)\Git\git-bash.exe").to_path_buf());
        for cand in candidates {
            if cand.exists() {
                let mut cmd = Command::new(&cand);
                if cand
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("git-bash.exe"))
                {
                    cmd.arg(format!("--cd={clean}"));
                } else {
                    cmd.current_dir(&clean).arg("--login").arg("-i");
                }
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
        open_in_terminal(dir)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = git_exe;
        open_in_terminal(dir)
    }
}

/// Opens a file in a lightweight OS text editor (`notepad.exe` / `open -t` / `$EDITOR`).
pub fn open_in_editor(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = clean_win(path);
        Command::new("notepad.exe").arg(&clean).spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").args(["-t"]).arg(path).spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(ed) = std::env::var("VISUAL").or_else(|_| std::env::var("EDITOR"))
            && !ed.trim().is_empty()
            && Command::new(ed.trim()).arg(path).spawn().is_ok()
        {
            return Ok(());
        }
        open_file_default(path)
    }
}
