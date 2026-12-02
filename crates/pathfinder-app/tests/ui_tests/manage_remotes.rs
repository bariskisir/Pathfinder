use super::common::prelude::*;

#[gpui_kit::test]
fn test_manage_remotes_full_workflow_and_connection_test(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let bare1 = TempDir::new().unwrap();
    let bare2 = TempDir::new().unwrap();
    let bare_push = TempDir::new().unwrap();
    for b in [&bare1, &bare2, &bare_push] {
        repo.runner()
            .run(&GitCommandSpec::new(b.path(), ["init", "--bare"]))
            .unwrap();
    }
    let url1 = bare1.path().to_str().unwrap().to_string();
    let url2 = bare2.path().to_str().unwrap().to_string();
    let push_url = bare_push.path().to_str().unwrap().to_string();

    // Seed bare1 with main branch so ls-remote reports >= 1 head
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["push", &url1, "HEAD:refs/heads/main"],
        ))
        .unwrap();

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
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // 1. Open Manage Remotes modal -> defaults name to "origin", fetch_after_add = true
    app_entity.update_in(cx, |app, window, cx| {
        app.open_manage_remotes_modal(window, cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, cx| {
        assert_eq!(app.modal_input_1.read(cx).value().as_ref(), "origin");
        assert!(matches!(
            app.modal,
            ActiveModal::ManageRemotes {
                editing_remote: None,
                fetch_after_add: true,
                test_status: None
            }
        ));
    });

    // 2. Test Connection against valid bare remote -> ok=true
    app_entity.update(cx, |app, cx| {
        app.test_remote_url_async(url1.clone(), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        if let ActiveModal::ManageRemotes {
            test_status: Some((ok, msg)),
            ..
        } = &app.modal
        {
            assert!(
                *ok,
                "expected valid remote connection to succeed, got: {msg}"
            );
        } else {
            panic!("expected test_status populated in ManageRemotes modal");
        }
    });

    // 3. Test Connection against invalid URL -> ok=false
    app_entity.update(cx, |app, cx| {
        app.test_remote_url_async(
            "file:///pathfinder_definitely_invalid_remote_999".into(),
            cx,
        );
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        if let ActiveModal::ManageRemotes {
            test_status: Some((ok, _)),
            ..
        } = &app.modal
        {
            assert!(!*ok, "expected invalid remote URL to report failure");
        } else {
            panic!("expected failure test_status");
        }
    });

    // 4. Add remote with separate Fetch & Push URLs, edit/rename it, render edit state, then remove
    app_entity.update(cx, |app, cx| {
        let u1 = url1.clone();
        let pu = push_url.clone();
        app.run_async_git_op(
            "Adding remote...",
            "Added remote",
            move |repo| repo.add_remote_full("origin", &u1, Some(&pu)),
            cx,
        );
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        let remotes = &app.active_tab().unwrap().remotes;
        assert_eq!(remotes.len(), 1);
        assert_eq!(remotes[0].name, "origin");
        assert_eq!(remotes[0].fetch_url, url1);
        assert_eq!(remotes[0].push_url, push_url);
    });

    // Render editing state
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::ManageRemotes {
            editing_remote: Some("origin".into()),
            fetch_after_add: false,
            test_status: None,
        };
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // Update remote (rename origin -> upstream, change URL to url2)
    app_entity.update(cx, |app, cx| {
        let u2 = url2.clone();
        app.run_async_git_op(
            "Updating remote...",
            "Updated remote",
            move |repo| repo.update_remote("origin", "upstream", &u2, None),
            cx,
        );
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        let remotes = &app.active_tab().unwrap().remotes;
        assert_eq!(remotes.len(), 1);
        assert_eq!(remotes[0].name, "upstream");
        assert_eq!(remotes[0].fetch_url, url2);
    });

    // Remove remote
    app_entity.update(cx, |app, cx| {
        app.run_async_git_op(
            "Removing remote...",
            "Removed remote",
            |repo| repo.remove_remote("upstream"),
            cx,
        );
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(app.active_tab().unwrap().remotes.is_empty());
    });
}
