use pathfinder_updater::TargetPlatform;
use pathfinder_updater::UpdateCheckResult;
use pathfinder_updater::UpdateConfig;
use pathfinder_updater::UpdateError;
use pathfinder_updater::check_for_updates;
use pretty_assertions::assert_eq;
use serde_json::json;
use std::time::Duration;

use crate::common::spawn_mock_http_server;

fn config(
    base_url: String,
    current_version: &str,
    target_platform: TargetPlatform,
) -> UpdateConfig {
    UpdateConfig {
        api_base_url: base_url,
        current_version: current_version.to_string(),
        include_prereleases: false,
        target_platform,
        timeout: Duration::from_secs(5),
        ..Default::default()
    }
}

#[test]
fn latest_release_returns_newer_version_and_matching_asset_metadata() {
    let release = json!({
        "tag_name": "v0.10.0",
        "name": "Pathfinder 0.10.0",
        "body": "- telemetry opt-out",
        "html_url": "https://github.com/bariskisir/pathfinder/releases/tag/v0.10.0",
        "published_at": "2026-12-13T00:00:00Z",
        "draft": false,
        "prerelease": false,
        "assets": [
            {
                "name": "pathfinder-0.10.0-windows-x86_64.zip",
                "browser_download_url": "https://example.invalid/windows.zip",
                "size": 10
            },
            {
                "name": "pathfinder-0.10.0-windows-x64-setup.exe",
                "browser_download_url": "https://example.invalid/setup.exe",
                "size": 20
            },
            {
                "name": "SHA256SUMS.txt",
                "browser_download_url": "https://example.invalid/SHA256SUMS.txt",
                "size": 30
            }
        ]
    });
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/repos/bariskisir/pathfinder/releases/latest".to_string(),
        "application/json".to_string(),
        release.to_string().into_bytes(),
    )]);

    let result =
        check_for_updates(&config(base_url, "0.9.0", TargetPlatform::WindowsX86_64)).unwrap();
    let info = match result {
        UpdateCheckResult::UpdateAvailable(info) => info,
        other => panic!("expected UpdateAvailable, got {other:?}"),
    };

    assert_eq!(info.version, "0.10.0");
    assert_eq!(info.tag_name, "v0.10.0");
    assert_eq!(info.title, "Pathfinder 0.10.0");
    assert_eq!(info.release_notes, "- telemetry opt-out");
    assert_eq!(
        info.html_url,
        "https://github.com/bariskisir/pathfinder/releases/tag/v0.10.0"
    );
    assert_eq!(info.published_at.as_deref(), Some("2026-12-13T00:00:00Z"));
    assert!(!info.prerelease);
    assert_eq!(info.asset_name, "pathfinder-0.10.0-windows-x64-setup.exe");
    assert_eq!(info.asset_download_url, "https://example.invalid/setup.exe");
    assert_eq!(info.asset_size_bytes, 20);
    assert_eq!(
        info.checksums_url.as_deref(),
        Some("https://example.invalid/SHA256SUMS.txt")
    );

    handle.join().unwrap();
}

#[test]
fn releases_at_or_below_current_version_report_up_to_date() {
    for (tag, current, expected_latest) in
        [("v0.9.0", "0.9.0", "0.9.0"), ("v0.8.9", "0.9.0", "0.8.9")]
    {
        let release = json!({ "tag_name": tag });
        let (base_url, handle) = spawn_mock_http_server(vec![(
            "/repos/bariskisir/pathfinder/releases/latest".to_string(),
            "application/json".to_string(),
            release.to_string().into_bytes(),
        )]);

        let result =
            check_for_updates(&config(base_url, current, TargetPlatform::WindowsX86_64)).unwrap();

        assert_eq!(
            result,
            UpdateCheckResult::UpToDate {
                current: current.to_string(),
                latest: expected_latest.to_string(),
            }
        );
        handle.join().unwrap();
    }
}

#[test]
fn missing_platform_asset_returns_no_matching_asset_on_windows() {
    let release = json!({
        "tag_name": "v0.10.0",
        "assets": [
            {
                "name": "pathfinder-0.10.0-macos-arm64.tar.gz",
                "browser_download_url": "https://example.invalid/macos.tar.gz",
                "size": 1
            }
        ]
    });
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/repos/bariskisir/pathfinder/releases/latest".to_string(),
        "application/json".to_string(),
        release.to_string().into_bytes(),
    )]);

    match check_for_updates(&config(base_url, "0.9.0", TargetPlatform::WindowsX86_64)) {
        Err(UpdateError::NoMatchingAsset(platform)) => {
            assert_eq!(platform, "windows-x86_64");
        }
        other => panic!("expected NoMatchingAsset, got {other:?}"),
    }

    handle.join().unwrap();
}

#[test]
fn linux_and_macos_checks_succeed_without_asset_and_block_auto_install() {
    let release = json!({
        "tag_name": "v0.11.0",
        "html_url": "https://github.com/bariskisir/pathfinder/releases/tag/v0.11.0",
        "assets": []
    });
    for plat in [TargetPlatform::LinuxX86_64, TargetPlatform::MacOsAarch64] {
        let (base_url, handle) = spawn_mock_http_server(vec![(
            "/repos/bariskisir/pathfinder/releases/latest".to_string(),
            "application/json".to_string(),
            release.to_string().into_bytes(),
        )]);
        let cfg = config(base_url, "0.10.0", plat);
        let UpdateCheckResult::UpdateAvailable(info) =
            check_for_updates(&cfg).expect("non-windows check should succeed")
        else {
            panic!("expected UpdateAvailable");
        };
        assert_eq!(
            info.releases_page_url("bariskisir", "pathfinder"),
            "https://github.com/bariskisir/pathfinder/releases/tag/v0.11.0"
        );
        assert!(matches!(
            pathfinder_updater::install_update(&info, &cfg),
            Err(UpdateError::UnsupportedAutoUpdate(_))
        ));
        handle.join().unwrap();
    }
}

#[test]
fn prerelease_checks_use_release_list_and_skip_drafts() {
    let releases = json!([
        {
            "tag_name": "v0.11.0-draft",
            "draft": true,
            "assets": []
        },
        {
            "tag_name": "v0.11.0-beta.1",
            "name": "Pathfinder Beta",
            "body": "",
            "html_url": "https://example.invalid/beta",
            "draft": false,
            "prerelease": true,
            "assets": [
                {
                    "name": "pathfinder-0.11.0-beta.1-linux-x86_64.tar.gz",
                    "browser_download_url": "https://example.invalid/linux.tar.gz",
                    "size": 128
                }
            ]
        }
    ]);
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/repos/bariskisir/pathfinder/releases".to_string(),
        "application/json".to_string(),
        releases.to_string().into_bytes(),
    )]);

    let mut config = config(base_url, "0.10.0", TargetPlatform::LinuxX86_64);
    config.include_prereleases = true;

    let result = check_for_updates(&config).unwrap();
    let info = match result {
        UpdateCheckResult::UpdateAvailable(info) => info,
        other => panic!("expected UpdateAvailable, got {other:?}"),
    };

    assert_eq!(info.version, "0.11.0-beta.1");
    assert_eq!(info.tag_name, "v0.11.0-beta.1");
    assert!(info.prerelease);
    assert_eq!(
        info.asset_name,
        "pathfinder-0.11.0-beta.1-linux-x86_64.tar.gz"
    );

    handle.join().unwrap();
}

#[test]
fn malformed_release_payloads_surface_network_or_version_errors() {
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/repos/bariskisir/pathfinder/releases/latest".to_string(),
        "application/json".to_string(),
        b"not-json".to_vec(),
    )]);

    assert!(matches!(
        check_for_updates(&config(base_url, "0.9.0", TargetPlatform::WindowsX86_64)),
        Err(UpdateError::Network(_))
    ));
    handle.join().unwrap();

    let release = json!({ "tag_name": "release-latest", "assets": [] });
    let (base_url, handle) = spawn_mock_http_server(vec![(
        "/repos/bariskisir/pathfinder/releases/latest".to_string(),
        "application/json".to_string(),
        release.to_string().into_bytes(),
    )]);

    assert!(matches!(
        check_for_updates(&config(base_url, "0.9.0", TargetPlatform::WindowsX86_64)),
        Err(UpdateError::InvalidVersion(_, _))
    ));
    handle.join().unwrap();
}
