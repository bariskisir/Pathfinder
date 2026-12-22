mod scenarios;
mod setup;

use flate2::Compression;
use flate2::write::GzEncoder;
use pathfinder_updater::*;
use pretty_assertions::assert_eq;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::thread;
use zip::write::SimpleFileOptions;

pub(super) fn make_zip_bytes(bin_name: &str, content: &[u8]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        zip.start_file(bin_name, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content).unwrap();
        zip.finish().unwrap();
    }
    cursor.into_inner()
}

pub(super) fn make_targz_bytes(bin_name: &str, content: &[u8]) -> Vec<u8> {
    let enc = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = tar::Builder::new(enc);
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    builder.append_data(&mut header, bin_name, content).unwrap();
    let enc = builder.into_inner().unwrap();
    enc.finish().unwrap()
}

pub(super) fn spawn_mock_release_server(
    routes: Vec<(String, String, Vec<u8>)>,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        for _ in 0..routes.len().max(1) {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut req_line = String::new();
            if reader.read_line(&mut req_line).is_err() {
                continue;
            }
            loop {
                let mut h = String::new();
                if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
                    break;
                }
            }
            let path = req_line.split_whitespace().nth(1).unwrap_or("/");
            if let Some((_, ctype, body)) = routes.iter().find(|(p, _, _)| p == path) {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(body);
            } else {
                let msg = b"Not Found";
                let header = format!(
                    "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    msg.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(msg);
            }
        }
    });
    (format!("http://{addr}"), handle)
}

#[test]
fn default_config_targets_bariskisir_pathfinder() {
    #[derive(serde::Serialize)]
    struct DefaultUpdateConfigSnapshot {
        repo_owner: String,
        repo_name: String,
        api_base_url: String,
        include_prereleases: bool,
    }

    let cfg = UpdateConfig::default();
    assert_eq!(cfg.repo_owner, "bariskisir");
    assert_eq!(cfg.repo_name, "pathfinder");
    assert_eq!(cfg.api_base_url, "https://api.github.com");
    insta::assert_json_snapshot!(
        "default_update_config",
        DefaultUpdateConfigSnapshot {
            repo_owner: cfg.repo_owner,
            repo_name: cfg.repo_name,
            api_base_url: cfg.api_base_url,
            include_prereleases: cfg.include_prereleases,
        }
    );
}

#[test]
fn semver_and_sha256_verification_work_and_reject_tampering() {
    assert!(parse_semver("v0.2.0").unwrap() > parse_semver("0.1.0").unwrap());
    let data = b"pathfinder binary payload";
    let digest = compute_sha256_hex(data);
    verify_sha256(data, &digest).unwrap();

    let sums = format!(
        "{digest}  pathfinder-windows-x86_64-v0.2.0.zip\n0000000000000000000000000000000000000000000000000000000000000000  other.tar.gz\n"
    );
    assert_eq!(
        parse_sha256sums(&sums, "pathfinder-windows-x86_64-v0.2.0.zip").as_deref(),
        Some(digest.as_str())
    );

    let err = verify_sha256(b"tampered payload", &digest).unwrap_err();
    assert!(matches!(err, UpdateError::ChecksumMismatch { .. }));
}

#[test]
fn archive_extraction_supports_zip_and_targz() {
    let zip_bytes = make_zip_bytes("pathfinder.exe", b"WIN_BIN_V2");
    let extracted_win = extract_binary_from_archive(
        &zip_bytes,
        "pathfinder-windows-x86_64-v0.2.0.zip",
        "pathfinder.exe",
    )
    .unwrap();
    assert_eq!(extracted_win, b"WIN_BIN_V2");

    let targz_bytes = make_targz_bytes("pathfinder", b"UNIX_BIN_V2");
    let extracted_unix = extract_binary_from_archive(
        &targz_bytes,
        "pathfinder-linux-x86_64-v0.2.0.tar.gz",
        "pathfinder",
    )
    .unwrap();
    assert_eq!(extracted_unix, b"UNIX_BIN_V2");
}
