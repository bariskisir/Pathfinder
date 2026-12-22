use pathfinder_core::platform::cache_dir;
use pathfinder_core::{
    PlatformKind, config_dir, current_platform, open_url, primary_modifier_label,
};
use pretty_assertions::assert_eq;

#[test]
fn config_and_cache_dirs_are_non_empty() {
    assert!(!config_dir().as_os_str().is_empty());
    assert!(!cache_dir().as_os_str().is_empty());
}

#[test]
fn primary_modifier_matches_os() {
    let label = primary_modifier_label();
    match current_platform() {
        PlatformKind::MacOs => assert_eq!(label, "⌘"),
        PlatformKind::Windows | PlatformKind::Linux => assert_eq!(label, "Ctrl"),
    }
}

#[test]
fn open_url_rejects_non_http_schemes() {
    let err = open_url("file:///etc/passwd").unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(open_url("javascript:alert(1)").is_err());
}
