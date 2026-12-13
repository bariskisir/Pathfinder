use pathfinder_updater::ReleaseInfo;
use pathfinder_updater::TargetPlatform;
use pathfinder_updater::UpdateConfig;
use pathfinder_updater::UpdateError;
use pathfinder_updater::compute_sha256_hex;
use pathfinder_updater::download_and_verify_release;
use pathfinder_updater::download_verified_asset_bytes;
use pretty_assertions::assert_eq;
use std::time::Duration;

use crate::common::make_zip_bytes;
use crate::common::spawn_mock_http_server;

fn test_config(base_url: String) -> UpdateConfig {
    UpdateConfig {
        api_base_url: base_url,
        current_version: "0.9.0".to_string(),
        target_platform: TargetPlatform::WindowsX86_64,
        timeout: Duration::from_secs(5),
        ..Default::default()
    }
}

fn release_info(
    asset_name: &str,
    asset_download_url: String,
    checksums_url: Option<String>,
    asset_size_bytes: u64,
) -> ReleaseInfo {
    ReleaseInfo {
        version: "0.10.0".to_string(),
        tag_name: "v0.10.0".to_string(),
        title: "Pathfinder 0.10.0".to_string(),
        release_notes: String::new(),
        html_url: String::new(),
        published_at: None,
        prerelease: false,
        asset_name: asset_name.to_string(),
        asset_download_url,
        asset_size_bytes,
        checksums_url,
    }
}

#[test]
fn download_verifies_sha256_and_extracts_archive_binary() {
    let binary = b"NEW_PATHFINDER_BINARY";
    let archive = make_zip_bytes(&[("pathfinder.exe", binary)]);
    let hash = compute_sha256_hex(&archive);
    let asset_name = "pathfinder-0.10.0-windows-x86_64.zip";
    let sums = format!("{hash}  {asset_name}\n").into_bytes();

    let (base_url, handle) = spawn_mock_http_server(vec![
        (
            format!("/download/{asset_name}"),
            "application/zip".to_string(),
            archive.clone(),
        ),
        (
            "/download/SHA256SUMS.txt".to_string(),
            "text/plain".to_string(),
            sums,
        ),
    ]);

    let release = release_info(
        asset_name,
        format!("{base_url}/download/{asset_name}"),
        Some(format!("{base_url}/download/SHA256SUMS.txt")),
        archive.len() as u64,
    );

    let extracted = download_and_verify_release(&release, &test_config(base_url)).unwrap();

    assert_eq!(extracted, binary);
    handle.join().unwrap();
}

#[test]
fn checksum_mismatch_and_missing_entries_abort_downloads() {
    let asset = b"payload";
    let asset_name = "pathfinder-windows-x86_64.zip";

    let (base_url, handle) = spawn_mock_http_server(vec![
        (
            "/asset".to_string(),
            "application/octet-stream".to_string(),
            asset.to_vec(),
        ),
        (
            "/sums".to_string(),
            "text/plain".to_string(),
            format!("{}  {asset_name}\n", "0".repeat(64)).into_bytes(),
        ),
    ]);
    let release = release_info(
        asset_name,
        format!("{base_url}/asset"),
        Some(format!("{base_url}/sums")),
        asset.len() as u64,
    );

    match download_verified_asset_bytes(&release, &test_config(base_url)) {
        Err(UpdateError::ChecksumMismatch { expected, actual }) => {
            assert_eq!(expected, "0".repeat(64));
            assert_eq!(actual, compute_sha256_hex(asset));
        }
        other => panic!("expected ChecksumMismatch, got {other:?}"),
    }
    handle.join().unwrap();

    let (base_url, handle) = spawn_mock_http_server(vec![
        (
            "/asset".to_string(),
            "application/octet-stream".to_string(),
            asset.to_vec(),
        ),
        (
            "/sums".to_string(),
            "text/plain".to_string(),
            format!("{}  other.zip\n", "1".repeat(64)).into_bytes(),
        ),
    ]);
    let release = release_info(
        asset_name,
        format!("{base_url}/asset"),
        Some(format!("{base_url}/sums")),
        asset.len() as u64,
    );

    match download_verified_asset_bytes(&release, &test_config(base_url)) {
        Err(UpdateError::ChecksumMissing(name)) => assert_eq!(name, asset_name),
        other => panic!("expected ChecksumMissing, got {other:?}"),
    }
    handle.join().unwrap();
}

#[test]
fn downloads_without_checksums_return_raw_bytes() {
    let asset = b"raw-release-bytes";
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/asset".to_string(),
        "application/octet-stream".to_string(),
        asset.to_vec(),
    )]);
    let release = release_info(
        "pathfinder-windows-x86_64.zip",
        format!("{base_url}/asset"),
        None,
        asset.len() as u64,
    );

    let downloaded = download_verified_asset_bytes(&release, &test_config(base_url)).unwrap();

    assert_eq!(downloaded, asset);
    handle.join().unwrap();
}

#[test]
fn exe_installers_are_returned_without_archive_extraction() {
    let installer = b"MOCK_SETUP_EXECUTABLE";
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/setup".to_string(),
        "application/octet-stream".to_string(),
        installer.to_vec(),
    )]);
    let release = release_info(
        "pathfinder-0.10.0-windows-x86_64-setup.exe",
        format!("{base_url}/setup"),
        None,
        installer.len() as u64,
    );

    let downloaded = download_and_verify_release(&release, &test_config(base_url)).unwrap();

    assert_eq!(downloaded, installer);
    handle.join().unwrap();
}

#[test]
fn platform_specific_archive_names_extract_the_expected_binary() {
    let binary = b"LINUX_PATHFINDER_BINARY";
    let archive = crate::common::make_tar_gz_bytes(&[("pathfinder-0.10.0/pathfinder", binary)]);
    let hash = compute_sha256_hex(&archive);
    let asset_name = "pathfinder-0.10.0-linux-x86_64.tar.gz";
    let sums = format!("{hash}  *{asset_name}\n").into_bytes();

    let (base_url, handle) = spawn_mock_http_server(vec![
        (
            format!("/download/{asset_name}"),
            "application/gzip".to_string(),
            archive.clone(),
        ),
        (
            "/download/SHA256SUMS.txt".to_string(),
            "text/plain".to_string(),
            sums,
        ),
    ]);

    let release = release_info(
        asset_name,
        format!("{base_url}/download/{asset_name}"),
        Some(format!("{base_url}/download/SHA256SUMS.txt")),
        archive.len() as u64,
    );
    let mut config = test_config(base_url);
    config.target_platform = TargetPlatform::LinuxX86_64;

    let extracted = download_and_verify_release(&release, &config).unwrap();

    assert_eq!(extracted, binary);
    handle.join().unwrap();
}
