use pathfinder_core::APP_VERSION;
use pathfinder_core::DEFAULT_REPO_NAME;
use pathfinder_core::DEFAULT_REPO_OWNER;
use pathfinder_updater::TargetPlatform;
use pathfinder_updater::UpdateConfig;
use pretty_assertions::assert_eq;
use std::time::Duration;

#[test]
fn platform_tokens_archives_and_binary_names_match_packaging() {
    for (platform, os, arch, archive_ext, binary_name) in [
        (
            TargetPlatform::WindowsX86_64,
            "windows",
            "x86_64",
            ".zip",
            "pathfinder.exe",
        ),
        (
            TargetPlatform::WindowsAarch64,
            "windows",
            "aarch64",
            ".zip",
            "pathfinder.exe",
        ),
        (
            TargetPlatform::LinuxX86_64,
            "linux",
            "x86_64",
            ".tar.gz",
            "pathfinder",
        ),
        (
            TargetPlatform::LinuxAarch64,
            "linux",
            "aarch64",
            ".tar.gz",
            "pathfinder",
        ),
        (
            TargetPlatform::MacOsX86_64,
            "macos",
            "x86_64",
            ".tar.gz",
            "pathfinder",
        ),
        (
            TargetPlatform::MacOsAarch64,
            "macos",
            "aarch64",
            ".tar.gz",
            "pathfinder",
        ),
    ] {
        assert_eq!(platform.os_token(), os);
        assert_eq!(platform.arch_token(), arch);
        assert_eq!(platform.archive_ext(), archive_ext);
        assert_eq!(platform.binary_name(), binary_name);
        assert_eq!(platform.display_name(), format!("{os}-{arch}"));
        assert!(platform.arch_aliases().contains(&arch));
    }
}

#[test]
fn current_platform_matches_the_host_target() {
    let platform = TargetPlatform::current();
    let expected_os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };

    assert_eq!(platform.os_token(), expected_os);
    assert!(platform.is_windows() == cfg!(target_os = "windows"));
    assert!(TargetPlatform::WindowsX86_64.supports_auto_update());
    assert!(TargetPlatform::WindowsAarch64.supports_auto_update());
    assert!(!TargetPlatform::LinuxX86_64.supports_auto_update());
    assert!(!TargetPlatform::LinuxAarch64.supports_auto_update());
    assert!(!TargetPlatform::MacOsX86_64.supports_auto_update());
    assert!(!TargetPlatform::MacOsAarch64.supports_auto_update());
}

#[test]
fn default_update_config_targets_the_canonical_repository_and_version() {
    let config = UpdateConfig::default();

    assert_eq!(config.repo_owner, DEFAULT_REPO_OWNER);
    assert_eq!(config.repo_name, DEFAULT_REPO_NAME);
    assert_eq!(config.current_version, APP_VERSION);
    assert_eq!(config.api_base_url, "https://api.github.com");
    assert!(!config.include_prereleases);
    assert_eq!(config.timeout, Duration::from_secs(15));
    assert_eq!(config.target_platform, TargetPlatform::current());
}
