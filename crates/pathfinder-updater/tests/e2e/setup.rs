use super::spawn_mock_release_server;
use pathfinder_updater::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

#[test]
fn setup_exe_asset_selected_without_checksums_and_downloaded_cleanly() {
    let setup_bytes = b"MOCK_NSIS_SETUP_EXECUTABLE".to_vec();
    let asset_name = "pathfinder-0.3.0-windows-x86_64-setup.exe";

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");

    let release_json = serde_json::json!({
        "tag_name": "v0.3.0",
        "name": "Pathfinder v0.3.0",
        "body": "Setup release",
        "html_url": "https://github.com/bariskisir/pathfinder/releases/tag/v0.3.0",
        "published_at": "2026-12-02T00:00:00Z",
        "draft": false,
        "prerelease": false,
        "assets": [
            {
                "name": asset_name,
                "browser_download_url": format!("{base_url}/download/{asset_name}"),
                "size": setup_bytes.len()
            }
        ]
    })
    .to_string()
    .into_bytes();

    let routes = [
        (
            "/repos/bariskisir/pathfinder/releases/latest".to_string(),
            "application/json".to_string(),
            release_json,
        ),
        (
            format!("/download/{asset_name}"),
            "application/octet-stream".to_string(),
            setup_bytes.clone(),
        ),
    ];

    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut req_line = String::new();
            reader.read_line(&mut req_line).unwrap();
            loop {
                let mut h = String::new();
                if reader.read_line(&mut h).unwrap_or(0) == 0 || h.trim().is_empty() {
                    break;
                }
            }
            let path = req_line.split_whitespace().nth(1).unwrap_or("/");
            let (_, ctype, body) = routes.iter().find(|(p, _, _)| p == path).unwrap();
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(body).unwrap();
        }
    });

    let cfg = UpdateConfig {
        api_base_url: base_url,
        current_version: "0.2.0".to_string(),
        target_platform: TargetPlatform::WindowsX86_64,
        timeout: Duration::from_secs(5),
        ..Default::default()
    };

    let check = check_for_updates(&cfg).unwrap();
    let UpdateCheckResult::UpdateAvailable(info) = check else {
        panic!("expected UpdateAvailable");
    };
    assert_eq!(info.version, "0.3.0");
    assert_eq!(info.asset_name, asset_name);
    assert!(info.checksums_url.is_none());

    let downloaded = download_and_verify_release(&info, &cfg).unwrap();
    assert_eq!(downloaded, setup_bytes);
    server.join().unwrap();
}

#[test]
fn all_platform_release_assets_select_matching_platform() {
    let assets_json = serde_json::json!({
        "tag_name": "v0.3.0",
        "name": "Pathfinder v0.3.0",
        "body": "",
        "html_url": "https://github.com/bariskisir/pathfinder/releases/tag/v0.3.0",
        "assets": [
            { "name": "pathfinder-0.3.0-windows-x64-setup.exe", "browser_download_url": "https://example.invalid/win-x64.exe", "size": 100 },
            { "name": "pathfinder-0.3.0-windows-arm64-setup.exe", "browser_download_url": "https://example.invalid/win-arm64.exe", "size": 100 },
            { "name": "pathfinder-0.3.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/mac-arm64.dmg", "size": 100 },
            { "name": "pathfinder-0.3.0-macos-arm64.tar.gz", "browser_download_url": "https://example.invalid/mac-arm64.tar.gz", "size": 100 },
            { "name": "pathfinder-0.3.0-macos-x64.dmg", "browser_download_url": "https://example.invalid/mac-x64.dmg", "size": 100 },
            { "name": "pathfinder-0.3.0-macos-x64.tar.gz", "browser_download_url": "https://example.invalid/mac-x64.tar.gz", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-amd64.deb", "browser_download_url": "https://example.invalid/lin-amd64.deb", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-x86_64.AppImage", "browser_download_url": "https://example.invalid/lin-x64.AppImage", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-x86_64.tar.gz", "browser_download_url": "https://example.invalid/lin-x64.tar.gz", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-arm64.deb", "browser_download_url": "https://example.invalid/lin-arm64.deb", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-aarch64.AppImage", "browser_download_url": "https://example.invalid/lin-arm64.AppImage", "size": 100 },
            { "name": "pathfinder-0.3.0-linux-aarch64.tar.gz", "browser_download_url": "https://example.invalid/lin-arm64.tar.gz", "size": 100 }
        ]
    })
    .to_string()
    .into_bytes();

    for (platform, expected) in [
        (
            TargetPlatform::WindowsX86_64,
            "pathfinder-0.3.0-windows-x64-setup.exe",
        ),
        (
            TargetPlatform::WindowsAarch64,
            "pathfinder-0.3.0-windows-arm64-setup.exe",
        ),
        (
            TargetPlatform::MacOsAarch64,
            "pathfinder-0.3.0-macos-arm64.tar.gz",
        ),
        (
            TargetPlatform::MacOsX86_64,
            "pathfinder-0.3.0-macos-x64.tar.gz",
        ),
        (
            TargetPlatform::LinuxX86_64,
            "pathfinder-0.3.0-linux-x86_64.tar.gz",
        ),
        (
            TargetPlatform::LinuxAarch64,
            "pathfinder-0.3.0-linux-aarch64.tar.gz",
        ),
    ] {
        let (base_url, handle) = spawn_mock_release_server(vec![(
            "/repos/bariskisir/pathfinder/releases/latest".to_string(),
            "application/json".to_string(),
            assets_json.clone(),
        )]);
        let cfg = UpdateConfig {
            api_base_url: base_url,
            current_version: "0.2.0".to_string(),
            target_platform: platform,
            timeout: Duration::from_secs(5),
            ..Default::default()
        };
        let UpdateCheckResult::UpdateAvailable(info) = check_for_updates(&cfg).unwrap() else {
            panic!("expected UpdateAvailable for {platform:?}");
        };
        assert_eq!(info.asset_name, expected);
        handle.join().unwrap();
    }
}
