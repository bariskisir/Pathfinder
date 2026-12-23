use super::common::{click_selector, create_temp_git_repo, draw_frame, launch_app};
use crate::git::CommitOptions;
use crate::state::ActiveSpecialView;
use gpui_kit::TestAppContext;
use std::fs;

#[gpui_kit::test]
fn test_toolbar_special_view_buttons_toggle_and_highlight_active(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/main.rs"), "fn main() { println!(\"hi\"); }\n").unwrap();

    repo.stage_files(&["src/main.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions { message: "base edit".into(), ..Default::default() }).unwrap();
    repo.create_branch("side", Some("HEAD"), true).unwrap();
    fs::write(repo.root().join("src/conflict.txt"), "theirs\n").unwrap();
    repo.stage_files(&["src/conflict.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions { message: "side commit".into(), ..Default::default() }).unwrap();
    repo.checkout("main").unwrap();
    fs::write(repo.root().join("src/conflict.txt"), "ours\n").unwrap();
    repo.stage_files(&["src/conflict.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions { message: "main commit".into(), ..Default::default() }).unwrap();
    let _ = repo.merge("side", crate::git::MergeMode::Default, false);

    fs::write(repo.root().join("src/main.rs"), "fn main() { println!(\"edited\"); }\n").unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    assert!(vcx.debug_bounds("tb-blame").is_some());
    assert!(vcx.debug_bounds("tb-log").is_none());
    assert!(vcx.debug_bounds("tb-investigate").is_none());
    assert!(vcx.debug_bounds("tb-conflicts").is_none());

    assert!(vcx.debug_bounds("tb-blame-active").is_none());
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());
    assert!(vcx.debug_bounds("tb-index-editor-active").is_none());

    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::Blame { .. }));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_some());
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());

    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::None));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_none());

    app_entity.update(vcx, |app, cx| {
        app.settings.toolbar_buttons.conflicts = true;
        cx.notify();
    });
    draw_frame(vcx);
    assert!(vcx.debug_bounds("tb-conflicts").is_some());

    click_selector(vcx, "tb-conflicts");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::ConflictSolver(_)));
    });
    assert!(vcx.debug_bounds("tb-conflicts-active").is_some());

    click_selector(vcx, "tb-conflicts");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::None));
    });
    assert!(vcx.debug_bounds("tb-conflicts-active").is_none());

    app_entity.update(vcx, |app, cx| {
        app.select_file("src/main.rs".into(), false, cx);
    });
    draw_frame(vcx);

    click_selector(vcx, "tb-index-editor");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::IndexEditor { .. }));
    });
    assert!(vcx.debug_bounds("tb-index-editor-active").is_some());

    click_selector(vcx, "tb-blame");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::Blame { .. }));
    });
    assert!(vcx.debug_bounds("tb-blame-active").is_some());
    assert!(vcx.debug_bounds("tb-index-editor-active").is_none());

    click_selector(vcx, "tb-blame");
    assert!(vcx.debug_bounds("tb-blame-active").is_none());
}
