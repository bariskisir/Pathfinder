use super::common::prelude::*;

fn click_sel(vcx: &mut VisualTestContext, selector: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos =
        vcx.debug_bounds(selector).unwrap_or_else(|| panic!("missing debug_bounds for `{selector}`")).center();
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

    for args in [
        &["branch", "feature/alpha"][..],
        &["branch", "feature/beta"][..],
        &["branch", "hotfix/solo"][..],
        &["tag", "release/v1"][..],
        &["tag", "release/v2"][..],
    ] {
        let out = std::process::Command::new("git").args(args).current_dir(repo.root()).output().unwrap();
        assert!(out.status.success(), "git {args:?} failed");
    }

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
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    assert!(
        vcx.debug_bounds("br-folder-local-feature").is_some(),
        "feature/ folder must be rendered when >= 2 local branches share `feature/`"
    );
    assert!(
        vcx.debug_bounds("br-folder-local-hotfix").is_none(),
        "hotfix/ must NOT become a folder when only 1 branch starts with `hotfix/`"
    );

    app.read_with(vcx, |a, _| {
        assert!(!a.active_tab().unwrap().branches_expanded_folders.contains("local:feature"));
    });
    click_sel(vcx, "br-folder-local-feature");
    app.read_with(vcx, |a, _| {
        assert!(a.active_tab().unwrap().branches_expanded_folders.contains("local:feature"));
    });
    click_sel(vcx, "br-folder-local-feature");
    app.read_with(vcx, |a, _| {
        assert!(!a.active_tab().unwrap().branches_expanded_folders.contains("local:feature"));
    });

    click_sel(vcx, "br-sec-tags");
    assert!(
        vcx.debug_bounds("br-folder-tags-release").is_some(),
        "release/ folder must be rendered when >= 2 tags share `release/`"
    );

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
        assert!(vcx.debug_bounds(sel).is_some(), "Local menu must render `{sel}` without clipping");
    }
    click_sel(vcx, "mi-clean");
    app.read_with(vcx, |a, _| {
        assert!(
            matches!(a.modal, ActiveModal::CleanWorkingTree { .. }),
            "Clicking Local -> Clean Working Tree... must open CleanWorkingTree modal"
        );
    });
    click_sel(vcx, "m-cancel");

    let first_hash =
        app.read_with(vcx, |a, _| a.active_tab().unwrap().journal.first().unwrap().commit.hash.clone());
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

#[gpui_kit::test]
fn clean_preview_is_bound_to_request_and_tab(cx: &mut TestAppContext) {
    let (first, repo) = create_temp_git_repo();
    let (second, other) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_dir.path().join("preferences.json"),
            Some(first.path().to_path_buf()),
            window,
            cx,
        )
    });
    vcx.run_until_parked();
    click_sel(vcx, "menu-btn-Local");
    click_sel(vcx, "mi-local-gc");
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::GarbageCollection { aggressive: false, prune_now: false }))
    });
    click_sel(vcx, "gc-cancel");
    click_sel(vcx, "menu-btn-Local");
    click_sel(vcx, "mi-clean");
    assert!(vcx.debug_bounds("cln-exec").is_none());
    click_sel(vcx, "m-cancel");
    for target in [&repo, &other] {
        fs::write(target.root().join("draft"), "keep").unwrap();
    }
    click_sel(vcx, "menu-btn-Local");
    click_sel(vcx, "mi-clean");
    click_sel(vcx, "cln-ignored-only");
    assert!(vcx.debug_bounds("cln-exec").is_none());
    click_sel(vcx, "cln-untracked");
    let request = app.read_with(vcx, |app, _| {
        let ActiveModal::CleanWorkingTree { request, preview: Some(_), .. } = app.modal else { panic!() };
        request
    });
    app.update(vcx, |app, cx| {
        app.open_repository_path(second.path().to_path_buf(), cx).unwrap();
    });
    vcx.run_until_parked();
    app.update(vcx, |app, cx| {
        assert_eq!(app.modal, ActiveModal::None);
        assert_eq!(
            app.active_tab().unwrap().repo.root().canonicalize().unwrap(),
            second.path().canonicalize().unwrap()
        );
        app.execute_clean(request, cx);
        app.open_clean_dialog(true, crate::git::CleanScope::Untracked, cx);
        app.modal = ActiveModal::None;
    });
    vcx.run_until_parked();
    app.read_with(vcx, |app, _| assert_eq!(app.modal, ActiveModal::None));
    click_sel(vcx, "menu-btn-Local");
    click_sel(vcx, "mi-clean");
    fs::write(other.root().join("late"), "keep").unwrap();
    click_sel(vcx, "cln-exec");
    assert!(other.root().join("late").exists());
    assert!(repo.root().join("draft").exists());
    assert!(other.root().join("draft").exists());
}
