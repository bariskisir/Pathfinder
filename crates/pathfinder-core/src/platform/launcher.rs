use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
fn normalize_windows_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('/', "\\");
    raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string()
}

/// Opens a file or directory in the OS native file manager (Explorer, Finder, or XDG).
pub fn open_in_file_manager(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = normalize_windows_path(path);
        let mut cmd = Command::new("explorer");
        if path.is_file() {
            // Pass `/select,` separately so Rust only quotes paths containing spaces.
            cmd.arg("/select,").arg(&clean);
        } else {
            cmd.arg(&clean);
        }
        cmd.spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("open");
        if path.is_file() {
            cmd.arg("-R").arg(path);
        } else {
            cmd.arg(path);
        }
        cmd.spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        Command::new("xdg-open").arg(target).spawn()?;
        Ok(())
    }
}

/// Opens an interactive system terminal rooted at `dir`.
pub fn open_in_terminal(dir: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let clean = normalize_windows_path(dir);
        if Command::new("wt.exe").args(["-d", &clean]).spawn().is_ok() {
            return Ok(());
        }
        if Command::new("pwsh.exe")
            .args(["-NoExit", "-WorkingDirectory", &clean])
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
        if Command::new("powershell.exe")
            .current_dir(&clean)
            .arg("-NoExit")
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
        Command::new("cmd.exe")
            .current_dir(&clean)
            .arg("/K")
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-a", "Terminal"])
            .arg(dir)
            .spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(term) = std::env::var("TERMINAL")
            && Command::new(term).current_dir(dir).spawn().is_ok()
        {
            return Ok(());
        }
        for candidate in [
            "x-terminal-emulator",
            "gnome-terminal",
            "konsole",
            "alacritty",
            "kitty",
            "xterm",
        ] {
            if Command::new(candidate).current_dir(dir).spawn().is_ok() {
                return Ok(());
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no supported terminal emulator found in PATH",
        ))
    }
}

/// Opens an external HTTP(S) URL in the user's default system web browser.
pub fn open_url(url: &str) -> std::io::Result<()> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://"))
        || trimmed.chars().any(char::is_control)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "only http:// and https:// URLs are allowed",
        ));
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // Invoke ShellExecute directly instead of `cmd /C start` so `&` query parameters
        // are never split or interpreted as shell command separators.
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(trimmed).spawn()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Command::new("xdg-open").arg(trimmed).spawn()?;
        Ok(())
    }
}
