use super::common::{bounds_of, click_selector, create_repo_with_files, init_app};
use gpui_kit::{Modifiers, TestAppContext};
use pathfinder_app::state::BranchesTab;
use pathfinder_git::{FetchOptions, PushOptions};
use std::process::Command;
use tempfile::TempDir;

#[gpui_kit::test]
fn test_branches_tabs_local_default_open_remote_and_tags_closed_until_clicked(
    cx: &mut TestAppContext,
) {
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

    // 1. Tabs sit horizontally side by side; Local is open by default while Remote & Tags are closed
    let b_local = bounds_of(&mut vcx, "br-tab-local");
    let b_remote = bounds_of(&mut vcx, "br-tab-remote");
    let b_tags = bounds_of(&mut vcx, "br-tab-tags");
    assert!(
        (f32::from(b_local.origin.y) - f32::from(b_remote.origin.y)).abs() < 2.0
            && (f32::from(b_remote.origin.y) - f32::from(b_tags.origin.y)).abs() < 2.0,
        "Local, Remote, and Tags tabs must sit on the same horizontal tab row"
    );
    assert!(
        b_local.origin.x < b_remote.origin.x && b_remote.origin.x < b_tags.origin.x,
        "Tabs must be ordered left-to-right: Local, Remote, Tags"
    );
    app_entity.read_with(&vcx, |app, _| {
        assert_eq!(app.active_tab().unwrap().branches_tab, BranchesTab::Local);
    });
    assert!(vcx.debug_bounds("lbr-0").is_some());
    assert!(vcx.debug_bounds("rbr-0").is_none());
    assert!(vcx.debug_bounds("tag-0").is_none());

    // 2. Click Remote tab -> Remote branches appear, Local & Tags hidden
    click_selector(&mut vcx, "br-tab-remote", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert_eq!(app.active_tab().unwrap().branches_tab, BranchesTab::Remote);
    });
    assert!(vcx.debug_bounds("rbr-0").is_some());
    assert!(vcx.debug_bounds("lbr-0").is_none());
    assert!(vcx.debug_bounds("tag-0").is_none());

    // 3. Click Tags tab -> Tags appear, Local & Remote hidden
    click_selector(&mut vcx, "br-tab-tags", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert_eq!(app.active_tab().unwrap().branches_tab, BranchesTab::Tags);
    });
    assert!(vcx.debug_bounds("tag-0").is_some());
    assert!(vcx.debug_bounds("lbr-0").is_none());
    assert!(vcx.debug_bounds("rbr-0").is_none());

    // 4. Click Local tab -> returns cleanly to Local branches
    click_selector(&mut vcx, "br-tab-local", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert_eq!(app.active_tab().unwrap().branches_tab, BranchesTab::Local);
    });
    assert!(vcx.debug_bounds("lbr-0").is_some());
}
