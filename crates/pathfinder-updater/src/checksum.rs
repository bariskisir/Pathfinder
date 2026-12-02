use crate::{UpdateError, UpdateResult};
use semver::Version;
use sha2::{Digest, Sha256};

pub fn parse_semver(raw: &str) -> UpdateResult<Version> {
    let normalized = raw.trim().trim_start_matches(['v', 'V']);
    Version::parse(normalized)
        .map_err(|e| UpdateError::InvalidVersion(raw.to_string(), e.to_string()))
}

pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> UpdateResult<()> {
    let actual = compute_sha256_hex(bytes);
    let expected = expected_hex.trim().to_ascii_lowercase();
    if actual != expected {
        return Err(UpdateError::ChecksumMismatch { expected, actual });
    }
    Ok(())
}

/// Parses standard `sha256sum` output (`<64-hex>  <filename>`) to locate the expected digest.
pub fn parse_sha256sums(content: &str, asset_name: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        let file_base = file.rsplit('/').next().unwrap_or(file);
        if file == asset_name || file_base == asset_name {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}
