use pathfinder_core::{APP_VERSION, DEFAULT_REPO_NAME, DEFAULT_REPO_OWNER};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("network request failed: {0}")]
    Network(String),

    #[error("invalid version string `{0}`: {1}")]
    InvalidVersion(String, String),

    #[error("no release asset available for platform {0}")]
    NoMatchingAsset(String),

    #[error(
        "automatic update installation is not supported on {0}; download the latest release from GitHub Releases"
    )]
    UnsupportedAutoUpdate(String),

    #[error("SHA-256 checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },

    #[error("checksum entry for `{0}` not found in SHA256SUMS.txt")]
    ChecksumMissing(String),

    #[error("archive extraction failed: {0}")]
    ArchiveError(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Canonical crate error alias matching repository rules.
pub type Error = UpdateError;

/// Legacy-compatible result alias backed by [`UpdateError`].
pub type UpdateResult<T> = std::result::Result<T, UpdateError>;

/// Canonical crate result alias backed by [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPlatform {
    WindowsX86_64,
    WindowsAarch64,
    LinuxX86_64,
    LinuxAarch64,
    MacOsAarch64,
    MacOsX86_64,
}

impl TargetPlatform {
    pub fn current() -> Self {
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        {
            Self::WindowsX86_64
        }
        #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
        {
            Self::WindowsAarch64
        }
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            Self::MacOsAarch64
        }
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        {
            Self::MacOsX86_64
        }
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        {
            Self::LinuxAarch64
        }
        #[cfg(not(any(
            all(target_os = "windows", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
        )))]
        {
            Self::LinuxX86_64
        }
    }

    pub fn os_token(self) -> &'static str {
        match self {
            Self::WindowsX86_64 | Self::WindowsAarch64 => "windows",
            Self::LinuxX86_64 | Self::LinuxAarch64 => "linux",
            Self::MacOsAarch64 | Self::MacOsX86_64 => "macos",
        }
    }

    pub fn arch_token(self) -> &'static str {
        match self {
            Self::WindowsX86_64 | Self::LinuxX86_64 | Self::MacOsX86_64 => "x86_64",
            Self::WindowsAarch64 | Self::LinuxAarch64 | Self::MacOsAarch64 => "aarch64",
        }
    }

    pub fn arch_aliases(self) -> &'static [&'static str] {
        match self {
            Self::WindowsX86_64 | Self::LinuxX86_64 | Self::MacOsX86_64 => {
                &["x86_64", "x64", "amd64"]
            }
            Self::WindowsAarch64 | Self::LinuxAarch64 | Self::MacOsAarch64 => &["aarch64", "arm64"],
        }
    }

    pub fn is_windows(self) -> bool {
        matches!(self, Self::WindowsX86_64 | Self::WindowsAarch64)
    }

    /// Returns `true` when in-app binary/installer execution is enabled on this OS (Windows only).
    /// Linux and macOS notify the user and open the GitHub Releases page for manual download.
    pub fn supports_auto_update(self) -> bool {
        self.is_windows()
    }

    pub fn archive_ext(self) -> &'static str {
        if self.is_windows() { ".zip" } else { ".tar.gz" }
    }

    pub fn binary_name(self) -> &'static str {
        if self.is_windows() {
            "pathfinder.exe"
        } else {
            "pathfinder"
        }
    }

    pub fn display_name(self) -> String {
        format!("{}-{}", self.os_token(), self.arch_token())
    }
}

#[derive(Debug, Clone)]
pub struct UpdateConfig {
    pub repo_owner: String,
    pub repo_name: String,
    pub api_base_url: String,
    pub current_version: String,
    pub include_prereleases: bool,
    pub target_platform: TargetPlatform,
    pub timeout: Duration,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            repo_owner: DEFAULT_REPO_OWNER.to_string(),
            repo_name: DEFAULT_REPO_NAME.to_string(),
            api_base_url: "https://api.github.com".to_string(),
            current_version: APP_VERSION.to_string(),
            include_prereleases: false,
            target_platform: TargetPlatform::current(),
            timeout: Duration::from_secs(15),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub release_notes: String,
    pub html_url: String,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub asset_name: String,
    pub asset_download_url: String,
    pub asset_size_bytes: u64,
    pub checksums_url: Option<String>,
}

impl ReleaseInfo {
    /// Returns the GitHub release page URL, falling back to the repository's `releases/latest`.
    pub fn releases_page_url(&self, owner: &str, repo: &str) -> String {
        let trimmed = self.html_url.trim();
        if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
            trimmed.to_string()
        } else {
            format!("https://github.com/{owner}/{repo}/releases/latest")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    UpToDate { current: String, latest: String },
    UpdateAvailable(ReleaseInfo),
}
