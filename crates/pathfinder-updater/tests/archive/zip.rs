use pathfinder_updater::UpdateError;
use pathfinder_updater::extract_binary_from_archive;
use pretty_assertions::assert_eq;

use crate::common::make_zip_bytes;

#[test]
fn extracts_nested_binary_by_basename_from_zip() {
    let archive = make_zip_bytes(&[
        ("pathfinder-0.9.0/README.md", b"readme"),
        ("pathfinder-0.9.0/bin/pathfinder.exe", b"binary"),
    ]);

    let extracted = extract_binary_from_archive(
        &archive,
        "pathfinder-0.9.0-windows-x86_64.zip",
        "pathfinder.exe",
    )
    .unwrap();

    assert_eq!(extracted, b"binary");
}

#[test]
fn binary_matching_is_case_insensitive_in_zip() {
    let archive = make_zip_bytes(&[("Pathfinder.EXE", b"binary")]);

    let extracted = extract_binary_from_archive(&archive, "release.zip", "pathfinder.exe").unwrap();

    assert_eq!(extracted, b"binary");
}

#[test]
fn missing_or_unsupported_zip_archives_report_archive_errors() {
    let archive = make_zip_bytes(&[("README.md", b"readme")]);

    match extract_binary_from_archive(&archive, "release.zip", "pathfinder.exe") {
        Err(UpdateError::ArchiveError(message)) => assert!(message.contains("not found")),
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(b"not a zip", "release.zip", "pathfinder.exe") {
        Err(UpdateError::ArchiveError(_)) => {}
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(&archive, "release.7z", "pathfinder.exe") {
        Err(UpdateError::ArchiveError(message)) => {
            assert!(message.contains("unsupported archive format"));
        }
        other => panic!("expected ArchiveError, got {other:?}"),
    }
}
