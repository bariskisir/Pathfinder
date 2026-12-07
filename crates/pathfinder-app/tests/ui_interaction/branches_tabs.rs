use super::common::{click_selector, create_repo_with_files, init_app};
use gpui_kit::{Modifiers, TestAppContext};
use pathfinder_git::{FetchOptions, PushOptions};
use std::process::Command;
use tempfile::TempDir;

#[gpui_kit::test]
fn test_branches_collapsible_tree_defaults_and_section_toggles(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["src/main.rs"]);
    let bare_dir = TempDir::new().unwrap();
    let bare_status = Command::new(repo.runner().git_executable())
        .args(["init", "--bare"])
        .arg(bare_dir.path())
        .status()
        .unwrap();
    assert!(bare_status.success());

    repo.add_remote("origin", &bare_dir.path().display().to_string())
        .unwrap();
    repo.create_branch("feat-local", None, false).unwrap();
    repo.create_tag("v0.2.0", None, Some("release 0.2.0"))
        .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("main".into()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();
    repo.fetch(&FetchOptions {
        remote: Some("origin".into()),
        ..Default::default()
    })
    .unwrap();

    let (_settings_dir, app_entity, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    // 1. Collapsible tree renders Local Branches & origin expanded by default, Tags collapsed
    assert!(vcx.debug_bounds("br-sec-local").is_some());
    assert!(vcx.debug_bounds("br-sec-remote-origin").is_some());
    assert!(vcx.debug_bounds("br-sec-tags").is_some());
    assert!(vcx.debug_bounds("lbr-0").is_some());
    assert!(vcx.debug_bounds("rbr-0").is_some());
    assert!(
        vcx.debug_bounds("tag-0").is_none(),
        "Tags section must be collapsed by default"
    );

    // 2. Click Tags header -> expands tags cleanly
    click_selector(&mut vcx, "br-sec-tags", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert!(app.active_tab().unwrap().branches_tags_expanded);
    });
    assert!(vcx.debug_bounds("tag-0").is_some());

    // 3. Click Local Branches header -> collapses local branches while keeping remotes & tags visible
    click_selector(&mut vcx, "br-sec-local", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert!(!app.active_tab().unwrap().branches_local_expanded);
    });
    assert!(vcx.debug_bounds("lbr-0").is_none());
    assert!(vcx.debug_bounds("rbr-0").is_some());
    assert!(vcx.debug_bounds("tag-0").is_some());

    // 4. Click Local Branches header again -> re-expands local branches
    click_selector(&mut vcx, "br-sec-local", Modifiers::default());
    assert!(vcx.debug_bounds("lbr-0").is_some());
}
