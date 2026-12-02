mod archive;
mod checksum;
mod github;
mod install;
mod types;

#[cfg(test)]
mod tests;

pub use archive::extract_binary_from_archive;
pub use checksum::{compute_sha256_hex, parse_semver, parse_sha256sums, verify_sha256};
pub use github::{check_for_updates, download_and_verify_release, download_verified_asset_bytes};
pub use install::{apply_binary_update, cleanup_old_binary, cleanup_old_binary_at, install_update};
pub use types::{
    ReleaseInfo, TargetPlatform, UpdateCheckResult, UpdateConfig, UpdateError, UpdateResult,
};
