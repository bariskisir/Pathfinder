use pathfinder_updater::cleanup_old_binary_at;
use std::fs;
use tempfile::TempDir;

#[test]
fn cleanup_removes_only_the_matching_old_binary() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("pathfinder.exe");
    let old = dir.path().join("pathfinder.exe.old");
    let unrelated = dir.path().join("notes.txt");
    fs::write(&target, b"current").unwrap();
    fs::write(&old, b"previous").unwrap();
    fs::write(&unrelated, b"keep").unwrap();

    cleanup_old_binary_at(&target);

    assert!(!old.exists());
    assert!(target.exists());
    assert!(unrelated.exists());
}

#[test]
fn cleanup_is_idempotent_when_backup_is_absent() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("pathfinder");

    cleanup_old_binary_at(&target);
    cleanup_old_binary_at(&target);

    assert!(!target.exists());
}
