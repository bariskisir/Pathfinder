//! Application identity constants and repository metadata for Pathfinder.

/// Canonical application brand name (always lowercase `f`).
pub const APP_NAME: &str = "Pathfinder";
/// Workspace semantic version compiled into the binary.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Maintainer handle.
pub const AUTHOR_NAME: &str = "bariskisir";
/// Maintainer homepage URL.
pub const AUTHOR_URL: &str = "https://www.bariskisir.com";
/// Default GitHub repository owner for update checks.
pub const DEFAULT_REPO_OWNER: &str = "bariskisir";
/// Default GitHub repository name for update checks.
pub const DEFAULT_REPO_NAME: &str = "pathfinder";
/// Public source repository URL.
pub const REPO_URL: &str = "https://github.com/bariskisir/pathfinder";
/// Public GitHub Releases URL.
pub const RELEASES_URL: &str = "https://github.com/bariskisir/pathfinder/releases";
/// Public GitHub Issues URL.
pub const ISSUES_URL: &str = "https://github.com/bariskisir/pathfinder/issues";
