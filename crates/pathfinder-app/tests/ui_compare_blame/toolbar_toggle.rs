use super::common::{click_selector, create_temp_git_repo, draw_frame, launch_app};
use gpui_kit::TestAppContext;
use pathfinder_app::state::ActiveSpecialView;
use pathfinder_git::CommitOptions;
use std::fs;

#[gpui_kit::test]
fn test_toolbar_special_view_buttons_toggle_and_highlight_active(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"hi\"); }\n",
    )
    .unwrap();

    // Prepare a real conflicted file via two diverging branches so Conflicts button opens solver.
    repo.stage_files(&["src/main.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "base edit".into(),
        ..Default::default()
    })
    .unwrap();
    repo.create_branch("side", Some("HEAD"), true).unwrap();
    fs::write(repo.root().join("src/conflict.txt"), "theirs\n").unwrap();
    repo.stage_files(&["src/conflict.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "side commit".into(),
        ..Default::default()
    })
    .unwrap();
    repo.checkout("main").unwrap();
    fs::write(repo.root().join("src/conflict.txt"), "ours\n").unwrap();
    repo.stage_files(&["src/conflict.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "main commit".into(),
        ..Default::default()
    })
    .unwrap();
    let _ = repo.merge("side", pathfinder_git::MergeMode::Default, false);

    // Also modify src/main.rs so Index Editor has a selectable file.
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"edited\"); }\n",
    )
    .unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    // Inspect toolbar shows only Blame by default; Log, Search, and Conflicts are opt-in.
    assert!(vcx.debug_bounds("tb-blame").is_some());
    assert!(vcx.debug_bounds("tb-log").is_none());
    assert!(vcx.debug_bounds("tb-investigate").is_none());
    assert!(vcx.debug_bounds("tb-conflicts").is_none());

    // Initially none of the toolbar view toggles are active.
    assert!(vcx.debug_bounds("tb-blame-active").is_none());
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());
    assert!(vcx.debug_bounds("tb-index-editor-active").is_none());

    // 1. Blame: 1st click opens & highlights active, 2nd click closes & clears active.
    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::Blame { .. }
        ));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_some());
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());

    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_none());

    // 2. Enable Conflicts button via granular toolbar configuration, then verify toggle behavior.
    app_entity.update(vcx, |app, cx| {
        app.settings.toolbar_buttons.conflicts = true;
        cx.notify();
    });
    draw_frame(vcx);
    assert!(vcx.debug_bounds("tb-conflicts").is_some());

    // Conflicts: 1st click opens Conflict Solver & highlights active, 2nd click closes.
    click_selector(vcx, "tb-conflicts");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::ConflictSolver(_)
        ));
    });
    assert!(vcx.debug_bounds("tb-conflicts-active").is_some());

    click_selector(vcx, "tb-conflicts");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
    });
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());

    // 3. Index Editor: select src/main.rs, 1st click opens & highlights active, 2nd click closes.
    app_entity.update(vcx, |app, cx| {
        app.select_file("src/main.rs".into(), false, cx);
    });
    draw_frame(vcx);

    click_selector(vcx, "tb-index-editor");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::IndexEditor { .. }
        ));
    });
    assert!(vcx.debug_bounds("tb-index-editor-active").is_some());

    // Switching directly from Index Editor to Blame moves the active highlight cleanly.
    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::Blame { .. }
        ));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_some());
    assert!(vcx.debug_bounds("tb-index-editor-active").is_none());

    // Clicking Blame again closes it.
    click_selector(vcx, "tb-blame");
    assert!(vcx.debug_bounds("tb-blame-active").is_none());
}
