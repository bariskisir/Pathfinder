//! Cross-platform GitHub Releases auto-updater with bounded downloads, `SHA256SUMS.txt`
//! verification, and atomic binary swap for **Pathfinder**.

#![deny(clippy::print_stdout, clippy::print_stderr)]

mod archive;
mod checksum;
mod github;
mod install;
mod types;

#[cfg(test)]
mod tests;

pub use archive::extract_binary_from_archive;
pub use checksum::compute_sha256_hex;
pub use checksum::parse_semver;
pub use checksum::parse_sha256sums;
pub use checksum::verify_sha256;
pub use github::check_for_updates;
pub use github::download_and_verify_release;
pub use github::download_verified_asset_bytes;
pub use install::apply_binary_update;
pub use install::cleanup_old_binary;
pub use install::cleanup_old_binary_at;
pub use install::install_update;
pub use types::Error;
pub use types::ReleaseInfo;
pub use types::Result;
pub use types::TargetPlatform;
pub use types::UpdateCheckResult;
pub use types::UpdateConfig;
pub use types::UpdateError;
pub use types::UpdateResult;
