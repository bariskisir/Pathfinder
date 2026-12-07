use super::common::prelude::*;
use gpui_kit::{AppContext, MouseButton, VisualContext, point, px};
use pathfinder_app::state::ContextMenuTarget;

#[gpui_kit::test]
fn test_single_open_repo_on_startup_and_switch(cx: &mut TestAppContext) {
    let (dir_a, repo_a) = create_temp_git_repo();
    let (dir_b, repo_b) = create_temp_git_repo();
    let (dir_c, repo_c) = create_temp_git_repo();

    let root_a = repo_a.root().to_path_buf();
    let root_b = repo_b.root().to_path_buf();
    let root_c = repo_c.root().to_path_buf();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    // Simulate legacy settings.json that had multiple saved projects AND multiple open_tabs.
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.reopen_last_repos = true;
        settings.confirm_before_exit = true;
        settings.register_repo(root_a.clone());
        settings.register_repo(root_b.clone());
        settings.register_repo(root_c.clone());
        settings.open_tabs = vec![root_a.clone(), root_b.clone(), root_c.clone()];
        PathFinderApp::new(settings, settings_path.clone(), None, window, cx)
    });

    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    // 1. Startup MUST open only the single last-active repo (root_c), not all three.
    app.read_with(vcx, |a, _| {
        assert_eq!(a.tabs.len(), 1);
        assert_eq!(a.active_tab_idx, 0);
        assert_eq!(a.active_tab().unwrap().repo.root(), root_c.as_path());
        assert_eq!(a.settings.open_tabs, vec![root_c.clone()]);
        assert_eq!(a.settings.recent_repos.len(), 3);
    });

    // 2. Switching to repo_a closes repo_c and opens only repo_a.
    app.update(vcx, |a, cx| {
        a.open_repo_bookmark(&root_a, cx);
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        assert_eq!(a.tabs.len(), 1);
        assert_eq!(a.active_tab_idx, 0);
        assert_eq!(a.active_tab().unwrap().repo.root(), root_a.as_path());
        assert_eq!(a.settings.open_tabs, vec![root_a.clone()]);
        assert_eq!(a.settings.recent_repos.len(), 3);
    });

    // 3. Rapid back-to-back switching keeps only the latest requested repo open.
    app.update(vcx, |a, cx| {
        a.open_repo_bookmark(&root_c, cx);
        a.open_repo_bookmark(&root_b, cx);
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        assert_eq!(a.tabs.len(), 1);
        assert_eq!(a.active_tab_idx, 0);
        assert_eq!(a.active_tab().unwrap().repo.root(), root_b.as_path());
        assert_eq!(a.settings.open_tabs, vec![root_b.clone()]);
    });

    // 4. Right-click menu on INACTIVE repo (root_a) matches exact spec + Move To submenu + Rename.
    app.update(vcx, |a, cx| {
        a.open_context_menu(
            ContextMenuTarget::Repository {
                path: root_a.clone(),
                name: "repo_a".to_string(),
                is_open: false,
                favorite: false,
            },
            point(px(120.0), px(80.0)),
            cx,
        );
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    for sel in [
        "ctx-repo-open",
        "ctx-repo-open-new-win",
        "ctx-repo-exp",
        "ctx-repo-term",
        "ctx-repo-pwsh",
        "ctx-repo-gitbash",
        "ctx-repo-reveal",
        "ctx-repo-vscode",
        "ctx-repo-close",
        "ctx-repo-log",
        "ctx-repo-pull",
        "ctx-repo-push",
        "ctx-repo-move-to",
        "ctx-repo-fav",
        "ctx-repo-rename",
        "ctx-repo-rm",
        "ctx-repo-copy-path",
    ] {
        assert!(
            vcx.debug_bounds(sel).is_some(),
            "inactive repo context menu missing `{sel}`"
        );
    }
    for absent in [
        "ctx-repo-commit",
        "ctx-repo-sync",
        "ctx-repo-refresh",
        "ctx-repo-settings",
    ] {
        assert!(
            vcx.debug_bounds(absent).is_none(),
            "inactive repo context menu must NOT show `{absent}`"
        );
    }

    // Click Move To to verify submenu flyout renders.
    let move_pos = vcx.debug_bounds("ctx-repo-move-to").unwrap().center();
    vcx.simulate_mouse_down(move_pos, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(move_pos, MouseButton::Left, Default::default());
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(
        vcx.debug_bounds("ctx-sub-repo-move-to").is_some(),
        "Move To submenu must render when activated"
    );

    // Click Open Repository in New Window -> opens root_a in a separate second window!
    let new_win_pos = vcx.debug_bounds("ctx-repo-open-new-win").unwrap().center();
    vcx.simulate_mouse_down(new_win_pos, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(new_win_pos, MouseButton::Left, Default::default());
    vcx.run_until_parked();
    assert_eq!(
        vcx.windows().len(),
        2,
        "Open Repository in New Window must spawn a second Pathfinder window"
    );
    // Window 1 still has root_b open untouched.
    app.read_with(vcx, |a, _| {
        assert_eq!(a.tabs.len(), 1);
        assert_eq!(a.active_tab().unwrap().repo.root(), root_b.as_path());
    });

    // 5. Right-click menu on ACTIVE repo (root_b) includes Commit, Sync, Refresh, Settings.
    app.update(vcx, |a, cx| {
        a.open_context_menu(
            ContextMenuTarget::Repository {
                path: root_b.clone(),
                name: "repo_b".to_string(),
                is_open: true,
                favorite: false,
            },
            point(px(120.0), px(80.0)),
            cx,
        );
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    for sel in [
        "ctx-repo-open",
        "ctx-repo-open-new-win",
        "ctx-repo-close",
        "ctx-repo-commit",
        "ctx-repo-log",
        "ctx-repo-pull",
        "ctx-repo-push",
        "ctx-repo-sync",
        "ctx-repo-refresh",
        "ctx-repo-move-to",
        "ctx-repo-fav",
        "ctx-repo-rename",
        "ctx-repo-rm",
        "ctx-repo-copy-path",
        "ctx-repo-settings",
    ] {
        assert!(
            vcx.debug_bounds(sel).is_some(),
            "active repo context menu missing `{sel}`"
        );
    }

    // 6. Verify Window 2 actually opened root_a, then close Window 2 cleanly without ExitConfirm.
    let win1_handle = vcx.window_handle();
    let (win2_handle, win2_entity) = vcx.read(|cx| {
        pathfinder_app::state::registered_main_windows(cx)
            .into_iter()
            .find(|(h, _)| *h != win1_handle)
            .expect("second registered Pathfinder window")
    });
    win2_entity.read_with(vcx, |a, _| {
        assert_eq!(a.tabs.len(), 1);
        assert_eq!(a.active_tab().unwrap().repo.root(), root_a.as_path());
    });
    let _ = vcx.update_window(win2_handle, |_, window, cx| {
        win2_entity.update(cx, |a, cx| {
            let allow_default = a.handle_window_close_request(window, cx);
            assert!(!allow_default);
            assert_eq!(a.modal, ActiveModal::None);
        });
    });
    vcx.run_until_parked();
    assert_eq!(vcx.windows().len(), 1);

    // 7. Closing the active repo leaves zero open repos and clears open_tabs.
    app.update(vcx, |a, cx| {
        a.close_context_menu(cx);
        a.close_tab(0, cx);
    });
    app.read_with(vcx, |a, _| {
        assert!(a.tabs.is_empty());
        assert!(a.settings.open_tabs.is_empty());
        assert_eq!(a.settings.recent_repos.len(), 3);
    });

    drop((dir_a, dir_b, dir_c));
}
