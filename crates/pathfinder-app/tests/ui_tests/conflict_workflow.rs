use super::common::prelude::*;

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("expected debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_conflict_auto_open_manual_edit_marker_guard_and_multifile_flow(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("a.rs"), "fn a() { base }\n").unwrap();
    fs::write(repo.root().join("b.rs"), "fn b() { base }\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "base ab".into(),
        ..Default::default()
    })
    .unwrap();

    repo.create_branch("other", None, true).unwrap();
    fs::write(repo.root().join("a.rs"), "fn a() { theirs }\n").unwrap();
    fs::write(repo.root().join("b.rs"), "fn b() { theirs }\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "theirs ab".into(),
        ..Default::default()
    })
    .unwrap();

    repo.checkout("main").unwrap();
    fs::write(repo.root().join("a.rs"), "fn a() { ours }\n").unwrap();
    fs::write(repo.root().join("b.rs"), "fn b() { ours }\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "ours ab".into(),
        ..Default::default()
    })
    .unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    vcx.run_until_parked();

    // Trigger merge via app async op -> auto-opens Conflict Solver + top Action Banner + file bar!
    app.update(vcx, |a, cx| {
        a.run_async_git_op(
            "merging",
            "merged",
            |r| r.merge("other", MergeMode::NoFastForward, false),
            cx,
        );
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    assert!(vcx.debug_bounds("action-banner-op").is_some());
    assert!(vcx.debug_bounds("conflict-solver-view").is_some());
    assert!(vcx.debug_bounds("cs-files-bar").is_some());

    // Guard: clicking Save & Mark Resolved while unresolved MUST warn and keep Conflict Solver open
    click_sel(vcx, "cs-save-resolved");
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::ConflictSolver(_)
        ));
        assert_eq!(a.toast.as_ref().unwrap().kind, ToastKind::Warning);
    });

    // Switch to manual Edit Result mode on a.rs, type custom merge, and Save -> auto-advances to b.rs!
    click_sel(vcx, "cs-edit-result");
    assert!(vcx.debug_bounds("cs-result-editor").is_some());
    app.update_in(vcx, |a, w, cx| {
        a.code_editor_input
            .update(cx, |s, cx| s.set_value("fn a() { custom }\n", w, cx));
    });
    click_sel(vcx, "cs-save-resolved");

    assert_eq!(
        fs::read_to_string(repo.root().join("a.rs")).unwrap(),
        "fn a() { custom }\n"
    );
    app.read_with(vcx, |a, _| {
        let ActiveSpecialView::ConflictSolver(doc) = &a.active_tab().unwrap().special_view else {
            panic!("must auto-advance to second conflicted file b.rs");
        };
        assert_eq!(doc.path, "b.rs");
    });

    // Close solver -> Changes pane shows conflict strip for b.rs -> reopen & resolve b.rs
    click_sel(vcx, "cs-close");
    app.update(vcx, |a, cx| a.select_file("b.rs".into(), false, cx));
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(vcx.debug_bounds("changes-conflict-strip").is_some());
    click_sel(vcx, "changes-open-conflict-solver");
    click_sel(vcx, "cs-all-ours");
    click_sel(vcx, "cs-save-resolved");

    app.read_with(vcx, |a, _| {
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
        assert_eq!(a.active_tab().unwrap().status.conflict_count(), 0);
    });
}
