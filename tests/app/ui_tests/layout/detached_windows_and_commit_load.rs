use super::common::prelude::*;
use crate::git::DiffScope;
use crate::state::BlameHighlightMode;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn test_commit_double_click_race_always_loads_files_and_detached_windows_open_side_by_side(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    for (dir, file, body) in
        [("a_dir", "a_dir/z_file.txt", "one\ntwo\n"), ("b_dir", "b_dir/a_file.txt", "hello\nworld\n")]
    {
        fs::create_dir_all(repo.root().join(dir)).unwrap();
        fs::write(repo.root().join(file), body).unwrap();
    }
    repo.stage_files(&["a_dir/z_file.txt".into(), "b_dir/a_file.txt".into()]).unwrap();
    let commit_msg = |m: &str| CommitOptions { message: m.into(), ..Default::default() };
    let hash_a = repo.commit(&commit_msg("commit nested files")).unwrap();
    fs::write(repo.root().join("gamma.txt"), "gamma line\n").unwrap();
    repo.stage_files(&["gamma.txt".into()]).unwrap();
    let hash_b = repo.commit(&commit_msg("commit gamma")).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path, Some(repo_dir.path().to_path_buf()), window, cx)
    });
    draw(vcx);
    assert_eq!(APP_VERSION, env!("CARGO_PKG_VERSION"));
    app.read_with(vcx, |a, _| {
        assert_eq!(a.blame_highlight_mode, BlameHighlightMode::ChangesSince);
        assert!(!a.ci_show_file_paths);
    });

    app.update(vcx, |a, cx| {
        a.refresh_active_repo(cx);
        assert!(a.busy_label.is_none());
    });
    draw(vcx);

    for (target_hash, expected_file) in [
        (&hash_a, "a_dir/z_file.txt"),
        (&hash_b, "gamma.txt"),
        (&hash_a, "b_dir/a_file.txt"),
        (&hash_b, "gamma.txt"),
    ] {
        app.update(vcx, |a, cx| {
            a.select_commit_single(target_hash.clone(), cx);
            a.inspect_commit_popup(target_hash.clone(), cx);
            a.select_commit_file_async(0, cx);
        });
        draw(vcx);
        draw(vcx);
        app.read_with(vcx, |a, _| {
            let tab = a.active_tab().expect("active tab");
            assert_eq!(tab.selected_commit_hash.as_deref(), Some(target_hash.as_str()));
            assert!(tab.loading_commit_hash.is_none());
            assert!(
                tab.selected_commit_files.iter().any(|f| f.path == expected_file),
                "expected `{expected_file}` in commit `{target_hash}` files, got {:?}",
                tab.selected_commit_files
            );
            if target_hash == &hash_a {
                let paths: Vec<&str> = tab.selected_commit_files.iter().map(|f| f.path.as_str()).collect();
                assert_eq!(paths, vec!["a_dir/z_file.txt", "b_dir/a_file.txt"]);
            }
            assert!(
                !tab.selected_commit_diffs.is_empty(),
                "expected first file diff to be populated for `{target_hash}`"
            );
        });
    }

    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        a.set_detached_detail_windows(true);
        cx.notify();
    });
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 1);

    app.update(vcx, |a, cx| {
        a.inspect_commit_popup(hash_a.clone(), cx);
    });
    draw(vcx);
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 2);
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::CommitInspector { .. }));
    });
    if cfg!(debug_assertions) {
        assert!(
            vcx.debug_bounds("pane-files").is_some(),
            "Main Working Tree must remain visible when Commit Details opens in a separate window"
        );
        assert!(
            vcx.debug_bounds("commit-inspector-popup").is_none(),
            "Commit Details must not overlay the main window in detached mode"
        );
    }

    app.update(vcx, |a, cx| {
        assert!(a.handle_commit_inspector_key("enter", cx));
    });
    draw(vcx);
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 3);
    app.read_with(vcx, |a, _| {
        assert!(
            matches!(a.modal, ActiveModal::CommitInspector { .. }),
            "Commit Details window must stay open alongside detached File Compare"
        );
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare { scope: DiffScope::Commit(_), .. }
        ));
    });

    app.update(vcx, |a, cx| {
        a.open_blame(Some("a_dir/z_file.txt".into()), None, cx);
    });
    draw(vcx);
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 3);
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.active_tab().unwrap().special_view, ActiveSpecialView::Blame { .. }));
    });

    app.update(vcx, crate::state::PathFinderApp::close_special_view);
    draw(vcx);
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 2);

    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        cx.notify();
    });
    draw(vcx);
    draw(vcx);
    assert_eq!(vcx.update(|_, cx| cx.windows().len()), 1);
    app.read_with(vcx, |a, _| {
        assert!(a.settings.inspector_window_bounds.is_some());
        assert!(a.settings.special_view_window_bounds.is_some());
    });
}
