use super::*;

#[test]
fn all_bundled_svg_icons_load_and_use_current_color() {
    let source = PathfinderAssets;
    assert_eq!(PathfinderIcon::ALL.len(), 57);

    for icon in PathfinderIcon::ALL {
        let path = icon.path();
        assert!(
            path.starts_with("icons/pf/") && path.ends_with(".svg"),
            "unexpected icon asset path: {path}"
        );
        let bytes = source
            .load(path.as_ref())
            .expect("asset lookup should not fail")
            .expect("bundled icon must exist");
        let text = std::str::from_utf8(&bytes).expect("SVG must be valid UTF-8");
        assert!(text.contains("<svg"), "{path} must contain <svg>");
        assert!(
            text.contains("currentColor"),
            "{path} must use currentColor so theme tinting works in Light & Dark modes"
        );
        let lower = text.to_ascii_lowercase();
        assert!(
            !lower.contains("stroke=\"white\"")
                && !lower.contains("fill=\"white\"")
                && !lower.contains("#ffffff"),
            "{path} must not hardcode white strokes or fills"
        );
    }
}

#[test]
fn icon_file_and_remote_url_mapping_cover_expected_types() {
    assert_eq!(
        PathfinderIcon::for_file("src/main.rs"),
        PathfinderIcon::FileTypeRs
    );
    assert_eq!(PathfinderIcon::for_file("Cargo.toml"), PathfinderIcon::Toml);
    assert_eq!(
        PathfinderIcon::for_file("locales/en.json"),
        PathfinderIcon::Json
    );
    assert_eq!(
        PathfinderIcon::for_file("README.md"),
        PathfinderIcon::Markdown
    );
    assert_eq!(
        PathfinderIcon::for_file("docs/logo.svg"),
        PathfinderIcon::FileTypeSvg
    );
    assert_eq!(PathfinderIcon::for_file("assets/"), PathfinderIcon::Folder);
    assert_eq!(
        PathfinderIcon::for_remote_url(Some("git@github.com:org/repo.git")),
        PathfinderIcon::GitHub
    );
    assert_eq!(
        PathfinderIcon::for_remote_url(Some("https://gitlab.example.com/team/app.git")),
        PathfinderIcon::GitLab
    );
    assert_eq!(
        PathfinderIcon::for_remote_url(Some("https://bitbucket.org/team/app.git")),
        PathfinderIcon::Bitbucket
    );
    assert_eq!(
        PathfinderIcon::for_remote_url(Some("https://dev.azure.com/org/proj/_git/repo")),
        PathfinderIcon::AzureDevOps
    );
    assert_eq!(
        PathfinderIcon::for_remote_url(Some("ssh://git.internal.corp/repo.git")),
        PathfinderIcon::Repository
    );
}
