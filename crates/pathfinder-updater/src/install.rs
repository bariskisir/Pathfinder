use crate::github::{download_and_verify_release, download_verified_asset_bytes};
use crate::{ReleaseInfo, UpdateConfig, UpdateError, UpdateResult};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Spawns an external installer completely detached from the current process and job object
/// so closing Pathfinder immediately afterwards never terminates the running setup wizard.
fn spawn_detached_installer(setup_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;

        let attempt = |flags: u32| {
            Command::new(setup_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(flags)
                .spawn()
        };
        match attempt(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB) {
            Ok(_) => Ok(()),
            Err(_) => attempt(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP).map(|_| ()),
        }
    }
    #[cfg(not(windows))]
    {
        Command::new(setup_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
    }
}

/// Safely replaces `target_exe` with `new_binary_bytes` using cross-platform
/// atomic swap (`.old` backup rename works even while a Windows `.exe` is running).
pub fn apply_binary_update(target_exe: &Path, new_binary_bytes: &[u8]) -> UpdateResult<PathBuf> {
    let parent = target_exe
        .parent()
        .ok_or_else(|| std::io::Error::other("target executable has no parent directory"))?;
    let file_name = target_exe
        .file_name()
        .ok_or_else(|| std::io::Error::other("target executable has no file name"))?
        .to_string_lossy();

    let mut staged = tempfile::Builder::new()
        .prefix(".pathfinder-stage-")
        .tempfile_in(parent)?;
    std::io::Write::write_all(&mut staged, new_binary_bytes)?;
    staged.as_file().sync_all()?;
    let staged_path = staged.into_temp_path();
    let backup_path = parent.join(format!("{file_name}.old"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staged_path, fs::Permissions::from_mode(0o755))?;
    }

    if backup_path.exists() {
        let _ = fs::remove_file(&backup_path);
    }
    if target_exe.exists() {
        fs::rename(target_exe, &backup_path)?;
    }

    if let Err(err) = staged_path.persist(target_exe) {
        // Roll back if swap fails.
        if backup_path.exists() {
            let _ = fs::rename(&backup_path, target_exe);
        }
        return Err(UpdateError::Io(err.error));
    }

    Ok(backup_path)
}

/// Removes any leftover `.old` executable from a previous auto-update on startup.
pub fn cleanup_old_binary_at(current_exe: &Path) {
    if let (Some(parent), Some(name)) = (current_exe.parent(), current_exe.file_name()) {
        let old = parent.join(format!("{}.old", name.to_string_lossy()));
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        cleanup_old_binary_at(&exe);
    }
}

/// Convenience helper performing download, optional verification, and installer launch (`.exe`)
/// or self-binary atomic replacement (`.zip` / `.tar.gz`).
#[tracing::instrument(name = "updater.install", level = "info", skip_all, fields(version = %release.version))]
pub fn install_update(release: &ReleaseInfo, config: &UpdateConfig) -> UpdateResult<PathBuf> {
    if !config.target_platform.supports_auto_update() {
        return Err(UpdateError::UnsupportedAutoUpdate(
            config.target_platform.display_name(),
        ));
    }

    if release.asset_name.to_ascii_lowercase().ends_with(".exe") {
        let setup_bytes = download_verified_asset_bytes(release, config)?;
        let safe_name = Path::new(&release.asset_name)
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty() && *s != "." && *s != "..")
            .unwrap_or("pathfinder-setup.exe");
        // Use a unique private temp directory instead of a predictable shared temp path (TOCTOU).
        let private_dir = tempfile::Builder::new()
            .prefix("pathfinder-setup-")
            .tempdir()?
            .keep();
        let setup_path = private_dir.join(safe_name);
        fs::write(&setup_path, &setup_bytes)?;
        spawn_detached_installer(&setup_path)?;
        return Ok(setup_path);
    }

    let bin_bytes = download_and_verify_release(release, config)?;
    let exe = std::env::current_exe()?;
    apply_binary_update(&exe, &bin_bytes)
}
