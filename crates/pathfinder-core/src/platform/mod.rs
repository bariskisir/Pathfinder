mod launcher;
mod launcher_ext;

pub use launcher::{open_in_file_manager, open_in_terminal, open_url};
pub use launcher_ext::{
    open_file_default, open_in_editor, open_in_git_bash, open_in_powershell, open_in_vscode,
    reveal_in_file_manager,
};

use directories::ProjectDirs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformKind {
    Windows,
    MacOs,
    Linux,
}

pub fn current_platform() -> PlatformKind {
    #[cfg(target_os = "windows")]
    {
        PlatformKind::Windows
    }
    #[cfg(target_os = "macos")]
    {
        PlatformKind::MacOs
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        PlatformKind::Linux
    }
}

pub fn primary_modifier_label() -> &'static str {
    match current_platform() {
        PlatformKind::MacOs => "⌘",
        PlatformKind::Windows | PlatformKind::Linux => "Ctrl",
    }
}

pub fn config_dir() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("dev", "bariskisir", "Pathfinder") {
        return dirs.config_dir().to_path_buf();
    }
    std::env::temp_dir().join("Pathfinder")
}

pub fn cache_dir() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("dev", "bariskisir", "Pathfinder") {
        return dirs.cache_dir().to_path_buf();
    }
    std::env::temp_dir().join("PathfinderCache")
}
