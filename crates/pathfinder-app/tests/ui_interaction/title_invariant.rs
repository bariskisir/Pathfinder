use super::common::*;
use gpui_kit::TestAppContext;
use pathfinder_app::state::ActiveSpecialView;
use pathfinder_core::{APP_VERSION, Perspective};
use std::fs;

#[gpui_kit::test]
fn test_window_title_never_changes_with_perspective_or_special_views(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["a.txt"]);
    repo.create_branch("feat-title", None, false).unwrap();
    fs::write(repo.root().join("a.txt"), "changed line\n").unwrap();

    let (_cfg, app, mut vcx) = init_app(cx, None);
    app.update(&mut vcx, |a, cx| {
        while !a.tabs.is_empty() {
            a.close_tab(0, cx);
        }
    });
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.formatted_window_title(),
            format!("Pathfinder v{APP_VERSION}")
        );
    });

    app.update(&mut vcx, |a, cx| {
        a.open_repository_path(repo_dir.path().to_path_buf(), cx)
            .unwrap();
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    let expected = format!(
        "{} [main] ({}) - Pathfinder v{APP_VERSION}",
        repo.repo_name(),
        repo.root().display()
    );
    for persp in [
        Perspective::WorkingTree,
        Perspective::Review,
        Perspective::Workflow,
        Perspective::LogGraph,
        Perspective::WorkingTree,
    ] {
        app.update(&mut vcx, |a, cx| a.set_perspective(persp, cx));
        vcx.run_until_parked();
        draw(&mut vcx);
        app.read_with(&vcx, |a, _| {
            assert_eq!(a.formatted_window_title(), expected);
        });
    }

    app.update(&mut vcx, |a, cx| {
        a.open_blame(Some("a.txt".into()), None, cx)
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::Blame { .. }
        ));
        assert_eq!(a.formatted_window_title(), expected);
    });

    app.update(&mut vcx, |a, cx| {
        a.open_file_compare(Some("a.txt".into()), cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.formatted_window_title(), expected);
    });

    app.update(&mut vcx, pathfinder_app::state::PathFinderApp::open_reflog);
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.formatted_window_title(), expected);
    });

    // Switching branches updates `[branch]` while keeping the exact same format.
    app.update(&mut vcx, |a, cx| {
        a.close_special_view(cx);
        a.checkout_ref("feat-title", cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    let expected_feat = format!(
        "{} [feat-title] ({}) - Pathfinder v{APP_VERSION}",
        repo.repo_name(),
        repo.root().display()
    );
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.formatted_window_title(), expected_feat);
    });
}
