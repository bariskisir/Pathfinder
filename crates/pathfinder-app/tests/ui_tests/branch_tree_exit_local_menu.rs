use super::common::prelude::*;

fn click_sel(vcx: &mut VisualTestContext, selector: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug_bounds for `{selector}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_mouse_down(pos, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(pos, MouseButton::Left, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_branch_tree_exit_confirm_local_menu_and_inspector_cleanup(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    // Create >= 2 sibling slash branches (`feature/alpha`, `feature/beta`), one single-sibling
    // slash branch (`hotfix/solo`), and >= 2 sibling slash tags (`release/v1`, `release/v2`).
    for args in [
        &["branch", "feature/alpha"][..],
        &["branch", "feature/beta"][..],
        &["branch", "hotfix/solo"][..],
        &["tag", "release/v1"][..],
        &["tag", "release/v2"][..],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(repo.root())
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} failed");
    }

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
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    // 1. Slash-delimited branch & tag tree (>= 2 siblings -> folder, 1 sibling -> flat leaf)
    assert!(
        vcx.debug_bounds("br-folder-local-feature").is_some(),
        "feature/ folder must be rendered when >= 2 local branches share `feature/`"
    );
    assert!(
        vcx.debug_bounds("br-folder-local-hotfix").is_none(),
        "hotfix/ must NOT become a folder when only 1 branch starts with `hotfix/`"
    );
    // Nested `feature/` folder starts collapsed; first click expands it, second collapses it.
    app.read_with(vcx, |a, _| {
        assert!(
            !a.active_tab()
                .unwrap()
                .branches_expanded_folders
                .contains("local:feature")
        );
    });
    click_sel(vcx, "br-folder-local-feature");
    app.read_with(vcx, |a, _| {
        assert!(
            a.active_tab()
                .unwrap()
                .branches_expanded_folders
                .contains("local:feature")
        );
    });
    click_sel(vcx, "br-folder-local-feature");
    app.read_with(vcx, |a, _| {
        assert!(
            !a.active_tab()
                .unwrap()
                .branches_expanded_folders
                .contains("local:feature")
        );
    });

    // Expand Tags -> `release/` folder renders for `release/v1` + `release/v2`.
    click_sel(vcx, "br-sec-tags");
    assert!(
        vcx.debug_bounds("br-folder-tags-release").is_some(),
        "release/ folder must be rendered when >= 2 tags share `release/`"
    );

    // 2. Local top menu contains Clean Working Tree, Stash items, and Run Garbage Collector
    click_sel(vcx, "menu-btn-Local");
    for sel in [
        "mi-fix-eol",
        "mi-stage",
        "mi-unstage",
        "mi-index-editor",
        "mi-clean",
        "mi-stash-all",
        "mi-stash-selection",
        "mi-apply-stash",
        "mi-rename-stash",
        "mi-drop-stash",
        "mi-local-gc",
    ] {
        assert!(
            vcx.debug_bounds(sel).is_some(),
            "Local menu must render `{sel}` without clipping"
        );
    }
    click_sel(vcx, "mi-clean");
    app.read_with(vcx, |a, _| {
        assert!(
            matches!(a.modal, ActiveModal::CleanWorkingTree { .. }),
            "Clicking Local -> Clean Working Tree... must open CleanWorkingTree modal"
        );
    });
    click_sel(vcx, "m-cancel");

    // 3. Closing Commit Details in WorkingTree perspective releases transient commit buffers
    let first_hash = app.read_with(vcx, |a, _| {
        a.active_tab()
            .unwrap()
            .journal
            .first()
            .unwrap()
            .commit
            .hash
            .clone()
    });
    app.update(vcx, |a, cx| {
        a.inspect_commit_popup(first_hash, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(!tab.selected_commit_files.is_empty());
        assert!(!tab.selected_commit_diffs.is_empty());
    });
    click_sel(vcx, "ci-close");
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(a.modal, ActiveModal::None);
        assert!(
            tab.selected_commit_files.is_empty(),
            "Closing Commit Details in WorkingTree must release selected_commit_files"
        );
        assert!(
            tab.selected_commit_diffs.is_empty(),
            "Closing Commit Details in WorkingTree must release selected_commit_diffs"
        );
    });

    // 4. Exit confirmation modal opens on request_exit, Cancel dismisses, Don't show again toggles
    app.update_in(vcx, |a, w, cx| {
        a.request_exit(w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::ExitConfirm);
        assert!(!a.exit_confirm_dont_show);
    });
    click_sel(vcx, "exit-confirm-dont-show");
    app.read_with(vcx, |a, _| {
        assert!(a.exit_confirm_dont_show);
    });
    click_sel(vcx, "m-cancel");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
        assert!(a.settings.confirm_before_exit);
    });
}
