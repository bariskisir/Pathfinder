use crate::github::{download_and_verify_release, download_verified_asset_bytes};
use crate::{ReleaseInfo, UpdateConfig, UpdateError, UpdateResult};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

    let staged_path = parent.join(format!("{file_name}.new"));
    let backup_path = parent.join(format!("{file_name}.old"));

    fs::write(&staged_path, new_binary_bytes)?;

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

    if let Err(err) = fs::rename(&staged_path, target_exe) {
        // Roll back if swap fails.
        if backup_path.exists() {
            let _ = fs::rename(&backup_path, target_exe);
        }
        return Err(UpdateError::Io(err));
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
pub fn install_update(release: &ReleaseInfo, config: &UpdateConfig) -> UpdateResult<PathBuf> {
    if release.asset_name.to_ascii_lowercase().ends_with(".exe") {
        let setup_bytes = download_verified_asset_bytes(release, config)?;
        let safe_name = Path::new(&release.asset_name)
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("pathfinder-setup.exe");
        let setup_path = std::env::temp_dir().join(safe_name);
        fs::write(&setup_path, &setup_bytes)?;
        Command::new(&setup_path).spawn()?;
        return Ok(setup_path);
    }

    let bin_bytes = download_and_verify_release(release, config)?;
    let exe = std::env::current_exe()?;
    apply_binary_update(&exe, &bin_bytes)
}
