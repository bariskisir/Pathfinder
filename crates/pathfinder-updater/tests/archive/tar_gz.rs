use pathfinder_updater::UpdateError;
use pathfinder_updater::extract_binary_from_archive;
use pretty_assertions::assert_eq;

use crate::common::make_tar_gz_bytes;

#[test]
fn extracts_nested_binary_from_tar_gz_and_tgz() {
    let archive = make_tar_gz_bytes(&[
        ("pathfinder-0.9.0/README.md", b"readme"),
        ("pathfinder-0.9.0/bin/pathfinder", b"binary"),
    ]);

    for name in [
        "pathfinder-0.9.0-linux-x86_64.tar.gz",
        "pathfinder-0.9.0-linux-x86_64.tgz",
    ] {
        let extracted = extract_binary_from_archive(&archive, name, "pathfinder").unwrap();
        assert_eq!(extracted, b"binary", "archive `{name}`");
    }
}

#[test]
fn missing_binary_or_corrupt_tar_reports_archive_errors() {
    let archive = make_tar_gz_bytes(&[("README.md", b"readme")]);

    match extract_binary_from_archive(&archive, "release.tar.gz", "pathfinder") {
        Err(UpdateError::ArchiveError(message)) => {
            assert!(message.contains("not found in tar.gz"));
        }
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(b"not gzip", "release.tar.gz", "pathfinder") {
        Err(UpdateError::ArchiveError(_)) => {}
        other => panic!("expected ArchiveError, got {other:?}"),
    }
}
