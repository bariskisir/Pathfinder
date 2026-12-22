use super::{make_zip_bytes, spawn_mock_release_server};
use pathfinder_updater::*;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;

#[test]
fn end_to_end_mock_github_release_check_download_verify_and_atomic_swap() {
    let new_bin = b"NEW_PATHFINDER_V0_2_0_BINARY";
    let zip_bytes = make_zip_bytes("pathfinder.exe", new_bin);
    let zip_sha = compute_sha256_hex(&zip_bytes);
    let asset_name = "pathfinder-windows-x86_64-v0.2.0.zip";
    let sums_body = format!("{zip_sha}  {asset_name}\n").into_bytes();

    // Bind first to know URL for JSON asset links
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");

    let release_json = serde_json::json!({
        "tag_name": "v0.2.0",
        "name": "Pathfinder v0.2.0",
        "body": "## What's New\n- Improved commit graph",
        "html_url": "https://github.com/bariskisir/pathfinder/releases/tag/v0.2.0",
        "published_at": "2026-12-01T00:00:00Z",
        "draft": false,
        "prerelease": false,
        "assets": [
            {
                "name": asset_name,
                "browser_download_url": format!("{base_url}/download/{asset_name}"),
                "size": zip_bytes.len()
            },
            {
                "name": "SHA256SUMS.txt",
                "browser_download_url": format!("{base_url}/download/SHA256SUMS.txt"),
                "size": sums_body.len()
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
            "application/zip".to_string(),
            zip_bytes,
        ),
        (
            "/download/SHA256SUMS.txt".to_string(),
            "text/plain".to_string(),
            sums_body,
        ),
    ];

    let server = thread::spawn(move || {
        for _ in 0..3 {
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
        repo_owner: "bariskisir".to_string(),
        repo_name: "pathfinder".to_string(),
        api_base_url: base_url,
        current_version: "0.1.0".to_string(),
        include_prereleases: false,
        target_platform: TargetPlatform::WindowsX86_64,
        timeout: Duration::from_secs(5),
    };

    let check = check_for_updates(&cfg).unwrap();
    let UpdateCheckResult::UpdateAvailable(info) = check else {
        panic!("expected UpdateAvailable");
    };
    assert_eq!(info.version, "0.2.0");
    assert_eq!(info.asset_name, asset_name);

    let extracted = download_and_verify_release(&info, &cfg).unwrap();
    assert_eq!(extracted, new_bin);

    // Atomic swap on disk + cleanup of `.old`
    let tmp = TempDir::new().unwrap();
    let fake_exe = tmp.path().join("pathfinder.exe");
    fs::write(&fake_exe, b"OLD_V0_1_0").unwrap();

    let backup = apply_binary_update(&fake_exe, &extracted).unwrap();
    assert_eq!(fs::read(&fake_exe).unwrap(), new_bin);
    assert_eq!(fs::read(&backup).unwrap(), b"OLD_V0_1_0");

    cleanup_old_binary_at(&fake_exe);
    assert!(!backup.exists());

    server.join().unwrap();
}

#[test]
fn up_to_date_when_latest_equals_current_and_404_errors_cleanly() {
    let json = serde_json::json!({
        "tag_name": "v0.1.0",
        "name": "v0.1.0",
        "body": "",
        "html_url": "",
        "assets": []
    })
    .to_string()
    .into_bytes();
    let (base_url, handle) = spawn_mock_release_server(vec![(
        "/repos/bariskisir/pathfinder/releases/latest".to_string(),
        "application/json".to_string(),
        json,
    )]);

    let cfg = UpdateConfig {
        api_base_url: base_url,
        current_version: "0.1.0".to_string(),
        ..Default::default()
    };
    let res = check_for_updates(&cfg).unwrap();
    assert_eq!(
        res,
        UpdateCheckResult::UpToDate {
            current: "0.1.0".to_string(),
            latest: "0.1.0".to_string()
        }
    );
    handle.join().unwrap();

    // 404 case
    let (base_404, handle_404) = spawn_mock_release_server(vec![]);
    let cfg_404 = UpdateConfig {
        api_base_url: base_404,
        ..Default::default()
    };
    assert!(matches!(
        check_for_updates(&cfg_404),
        Err(UpdateError::Network(_))
    ));
    handle_404.join().unwrap();
}
