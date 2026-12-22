use super::common::prelude::*;

#[gpui_kit::test]
fn test_clone_wizard_three_steps_browse_validation_and_real_clone(cx: &mut TestAppContext) {
    let (src_dir, src_repo) = create_temp_git_repo();
    src_repo.create_branch("release-1", None, true).unwrap();
    fs::write(src_repo.root().join("release.txt"), "rel1\n").unwrap();
    src_repo.stage_all().unwrap();
    src_repo
        .commit(&CommitOptions {
            message: "release branch commit".into(),
            ..Default::default()
        })
        .unwrap();
    src_repo.checkout("main").unwrap();

    // Prepare bare remote with named repo folder `sample-project.git` so auto-derived name = `sample-project`
    let bare_root = TempDir::new().unwrap();
    let bare_path = bare_root.path().join("sample-project.git");
    fs::create_dir_all(&bare_path).unwrap();
    src_repo
        .runner()
        .run(&GitCommandSpec::new(&bare_path, ["init", "--bare"]))
        .unwrap();
    let bare_url = bare_path.to_str().unwrap().to_string();
    src_repo.add_remote("origin", &bare_url).unwrap();
    src_repo
        .runner()
        .run(&GitCommandSpec::new(
            src_repo.root(),
            ["push", "--all", "origin"],
        ))
        .unwrap();

    let clone_parent = TempDir::new().unwrap();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(src_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // 1. Open 3-step Clone Wizard -> verify URL-only Step 1 (no provider picker, Browse always available)
    app_entity.update_in(cx, |app, window, cx| {
        app.open_clone_wizard(window, cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("clone-browse-src").is_some(),
        "Step 1 must always show inline folder Browse button"
    );
    assert!(cx.debug_bounds("clone-src-remote").is_none());
    assert!(cx.debug_bounds("clone-src-local").is_none());
    assert!(cx.debug_bounds("clone-prov-0").is_none());
    assert!(cx.debug_bounds("clone-next-btn").is_some());

    // Enter bare repo URL and probe remote branches live
    app_entity.update_in(cx, |app, window, cx| {
        app.modal_input_1
            .update(cx, |s, cx| s.set_value(bare_url.clone(), window, cx));
        app.probe_clone_remote_branches_async(cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        if let ActiveModal::CloneRepo(st) = &app.modal {
            assert!(st.discovered_branches.contains(&"main".to_string()));
            assert!(st.discovered_branches.contains(&"release-1".to_string()));
            assert!(st.probe_status.as_ref().is_some_and(|(ok, _)| *ok));
        } else {
            panic!("expected CloneRepo wizard");
        }
    });

    // 2. Click REAL Next > button -> Step 2 (Selection) -> toggle options & pick branch from dropdown
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let next1 = cx.debug_bounds("clone-next-btn").unwrap();
    cx.simulate_mouse_move(next1.center(), None, Default::default());
    cx.simulate_click(next1.center(), Default::default());
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(cx.debug_bounds("clone-opt-all-heads").is_some());
    assert!(cx.debug_bounds("clone-opt-submodules").is_some());
    assert!(cx.debug_bounds("clone-opt-shallow").is_some());
    assert!(cx.debug_bounds("clone-opt-partial").is_some());
    assert!(cx.debug_bounds("clone-branch-picker-btn").is_some());
    assert!(cx.debug_bounds("clone-branch-refresh-btn").is_some());

    let picker_btn = cx.debug_bounds("clone-branch-picker-btn").unwrap();
    cx.simulate_mouse_move(picker_btn.center(), None, Default::default());
    cx.simulate_click(picker_btn.center(), Default::default());
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(cx.debug_bounds("clone-branch-dropdown-list").is_some());
    assert!(cx.debug_bounds("clone-branch-opt-default").is_some());

    let release_opt_idx = app_entity.read_with(cx, |app, _| {
        let ActiveModal::CloneRepo(st) = &app.modal else {
            panic!("expected CloneRepo wizard");
        };
        st.discovered_branches
            .iter()
            .position(|b| b == "release-1")
            .expect("release-1 must be listed in discovered_branches")
    });
    let release_opt_id = match release_opt_idx {
        0 => "clone-branch-opt-0",
        1 => "clone-branch-opt-1",
        other => panic!("unexpected branch index `{other}`"),
    };
    let release_bounds = cx
        .debug_bounds(release_opt_id)
        .unwrap_or_else(|| panic!("expected `{release_opt_id}` in dropdown"));
    cx.simulate_mouse_move(release_bounds.center(), None, Default::default());
    cx.simulate_click(release_bounds.center(), Default::default());
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let ActiveModal::CloneRepo(st) = &app.modal else {
            panic!("expected CloneRepo wizard");
        };
        assert_eq!(st.branch, "release-1");
        assert!(!st.branch_picker_open);
    });

    // 3. Click REAL Next > button -> Step 3 (Local Directory)
    let next2 = cx.debug_bounds("clone-next-btn").unwrap();
    cx.simulate_mouse_move(next2.center(), None, Default::default());
    cx.simulate_click(next2.center(), Default::default());
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("clone-browse-dest").is_some(),
        "Step 3 Local Directory MUST render clickable Browse destination button"
    );
    app_entity.read_with(cx, |app, cx| {
        assert_eq!(
            app.modal_input_3.read(cx).value().as_ref(),
            "sample-project",
            "Directory Name must auto-derive from URL"
        );
    });
    super::clone_wizard_steps::verify_validation_and_finish(
        &app_entity,
        src_dir.path(),
        clone_parent.path(),
        cx,
    );
}
