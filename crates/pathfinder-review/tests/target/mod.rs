use pathfinder_review::{ReviewError, ReviewProviderKind, detect_review_target};

#[test]
fn detects_github_gitlab_and_enterprise_review_targets() {
    let gh = detect_review_target("git@github.com:bariskisir/pathfinder.git", None, None)
        .expect("github scp");
    assert_eq!(gh.provider, ReviewProviderKind::GitHub);
    assert_eq!(gh.api_base_url, "https://api.github.com");
    assert_eq!(gh.project_path, "bariskisir/pathfinder");

    let gl = detect_review_target(
        "https://gitlab.example.com/group/sub/repo.git",
        None,
        Some("https://gitlab.example.com/api/v4/"),
    )
    .expect("gitlab nested");
    assert_eq!(gl.provider, ReviewProviderKind::GitLab);
    assert_eq!(gl.project_path, "group/sub/repo");
    assert_eq!(gl.api_base_url, "https://gitlab.example.com/api/v4");

    assert!(matches!(
        detect_review_target("https://codeberg.org/forge/app.git", None, None),
        Err(ReviewError::UnsupportedHost(_))
    ));
}
