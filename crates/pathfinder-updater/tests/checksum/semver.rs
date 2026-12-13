use pathfinder_updater::UpdateError;
use pathfinder_updater::parse_semver;
use pretty_assertions::assert_eq;

#[test]
fn semver_parser_accepts_optional_v_prefix_whitespace_and_metadata() {
    let version = parse_semver("  V2.4.1-beta.2+build.9  ").expect("valid semver");

    assert_eq!(version.major, 2);
    assert_eq!(version.minor, 4);
    assert_eq!(version.patch, 1);
    assert_eq!(version.pre.as_str(), "beta.2");
    assert_eq!(version.build.as_str(), "build.9");
    assert_eq!(parse_semver("v0.9.0").unwrap().to_string(), "0.9.0");
}

#[test]
fn semver_ordering_matches_release_precedence() {
    assert!(parse_semver("v1.10.0").unwrap() > parse_semver("v1.9.9").unwrap());
    assert!(parse_semver("1.0.0-rc.1").unwrap() < parse_semver("1.0.0").unwrap());
    assert!(parse_semver("1.0.0").unwrap() > parse_semver("1.0.0-beta.11").unwrap());
}

#[test]
fn invalid_semver_preserves_the_original_input() {
    match parse_semver("release-2026-01") {
        Err(UpdateError::InvalidVersion(raw, detail)) => {
            assert_eq!(raw, "release-2026-01");
            assert!(!detail.is_empty());
        }
        other => panic!("expected InvalidVersion, got {other:?}"),
    }
}
