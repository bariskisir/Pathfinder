use crate::archive::extract_binary_from_archive;
use crate::checksum::{parse_semver, parse_sha256sums, verify_sha256};
use crate::types::{
    ReleaseInfo, TargetPlatform, UpdateCheckResult, UpdateConfig, UpdateError, UpdateResult,
};
use serde::Deserialize;
use std::io::Read;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn make_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}

/// Queries GitHub Releases (`bariskisir/pathfinder` by default) for a newer release.
#[tracing::instrument(name = "updater.check", level = "info", skip_all)]
pub fn check_for_updates(config: &UpdateConfig) -> UpdateResult<UpdateCheckResult> {
    let current = parse_semver(&config.current_version)?;
    let base = config.api_base_url.trim_end_matches('/');
    let agent = make_agent(config.timeout);
    let ua = format!("Pathfinder/{}", config.current_version);

    let release: GithubRelease = if config.include_prereleases {
        let url = format!(
            "{base}/repos/{}/{}/releases",
            config.repo_owner, config.repo_name
        );
        let mut resp = agent
            .get(&url)
            .header("User-Agent", &ua)
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        let releases: Vec<GithubRelease> = resp
            .body_mut()
            .read_json()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        releases
            .into_iter()
            .find(|r| !r.draft)
            .ok_or_else(|| UpdateError::Network("no published releases found".to_string()))?
    } else {
        let url = format!(
            "{base}/repos/{}/{}/releases/latest",
            config.repo_owner, config.repo_name
        );
        let mut resp = agent
            .get(&url)
            .header("User-Agent", &ua)
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        resp.body_mut()
            .read_json()
            .map_err(|e| UpdateError::Network(e.to_string()))?
    };

    let latest = parse_semver(&release.tag_name)?;
    if latest <= current {
        return Ok(UpdateCheckResult::UpToDate {
            current: current.to_string(),
            latest: latest.to_string(),
        });
    }

    let asset = select_platform_asset(&release.assets, config.target_platform);
    let asset =
        if config.target_platform.supports_auto_update() {
            Some(asset.ok_or_else(|| {
                UpdateError::NoMatchingAsset(config.target_platform.display_name())
            })?)
        } else {
            asset
        };
    let checksums_url = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|a| a.browser_download_url.clone());

    Ok(UpdateCheckResult::UpdateAvailable(ReleaseInfo {
        version: latest.to_string(),
        tag_name: release.tag_name.clone(),
        title: release.name.unwrap_or_else(|| release.tag_name.clone()),
        release_notes: release.body.unwrap_or_default(),
        html_url: release.html_url,
        published_at: release.published_at,
        prerelease: release.prerelease,
        asset_name: asset.map_or_else(String::new, |a| a.name.clone()),
        asset_download_url: asset.map_or_else(String::new, |a| a.browser_download_url.clone()),
        asset_size_bytes: asset.map_or(0, |a| a.size),
        checksums_url,
    }))
}

fn select_platform_asset(assets: &[GithubAsset], platform: TargetPlatform) -> Option<&GithubAsset> {
    let os = platform.os_token();
    let aliases = platform.arch_aliases();
    let ext = platform.archive_ext();
    let matches_arch = |lower: &str| aliases.iter().any(|a| lower.contains(a));
    if platform.is_windows()
        && let Some(setup) = assets.iter().find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.contains(os) && matches_arch(&lower) && lower.ends_with(".exe")
        })
    {
        return Some(setup);
    }
    assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        lower.contains(os) && matches_arch(&lower) && lower.ends_with(ext)
    })
}

/// Downloads the release asset and validates SHA-256 against `SHA256SUMS.txt` when present.
#[tracing::instrument(name = "updater.download_asset", level = "info", skip_all, fields(asset = %release.asset_name))]
pub fn download_verified_asset_bytes(
    release: &ReleaseInfo,
    config: &UpdateConfig,
) -> UpdateResult<Vec<u8>> {
    let agent = make_agent(Duration::from_secs(120));
    let ua = format!("Pathfinder/{}", config.current_version);

    let mut resp = agent
        .get(&release.asset_download_url)
        .header("User-Agent", &ua)
        .call()
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    const MAX_DOWNLOAD_BYTES: u64 = 256 * 1024 * 1024;
    let mut asset_bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(MAX_DOWNLOAD_BYTES + 1)
        .read_to_end(&mut asset_bytes)?;
    if asset_bytes.len() as u64 > MAX_DOWNLOAD_BYTES {
        return Err(UpdateError::Network(
            "release asset exceeds maximum allowed download size".to_string(),
        ));
    }

    if let Some(sums_url) = &release.checksums_url {
        let mut sums_resp = agent
            .get(sums_url)
            .header("User-Agent", &ua)
            .call()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        let sums_text = sums_resp
            .body_mut()
            .read_to_string()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        let expected = parse_sha256sums(&sums_text, &release.asset_name)
            .ok_or_else(|| UpdateError::ChecksumMissing(release.asset_name.clone()))?;
        verify_sha256(&asset_bytes, &expected)?;
    }

    Ok(asset_bytes)
}

/// Downloads the release archive, validates SHA-256 against `SHA256SUMS.txt` when present,
/// and extracts the target platform's `pathfinder` binary bytes (or returns raw installer bytes for `.exe`).
pub fn download_and_verify_release(
    release: &ReleaseInfo,
    config: &UpdateConfig,
) -> UpdateResult<Vec<u8>> {
    let asset_bytes = download_verified_asset_bytes(release, config)?;
    if release.asset_name.to_ascii_lowercase().ends_with(".exe") {
        return Ok(asset_bytes);
    }

    extract_binary_from_archive(
        &asset_bytes,
        &release.asset_name,
        config.target_platform.binary_name(),
    )
}
