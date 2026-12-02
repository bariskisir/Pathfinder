use super::common::prelude::*;

#[gpui_kit::test]
fn test_live_bitbucket_clone_wizard_and_remote_sync_ui(cx: &mut TestAppContext) {
    let flag = std::env::var("LIVE_TESTS").unwrap_or_default();
    if !matches!(flag.trim(), "1" | "true" | "TRUE" | "yes" | "YES") {
        return;
    }

    let runner = SystemGitRunner::new(None, OutputLog::new());
    let local_ref = std::path::Path::new(r"C:\Users\white\main\gitrepos\testfinder");
    let remote_url = if local_ref.is_dir()
        && let Ok(repo) = GitRepository::open(local_ref, runner)
        && let Ok(remotes) = repo.list_remotes()
        && let Some(origin) = remotes.into_iter().find(|r| r.name == "origin")
    {
        origin.fetch_url
    } else {
        "git@ssh.bitbucket.org:bariskisir/testfinder.git".to_string()
    };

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
        PathFinderApp::new(settings, settings_path, None, window, cx)
    });
    cx.run_until_parked();

    // 1. Open Clone Wizard -> enter live Bitbucket URL -> probe branches -> Step 2 -> Step 3 -> Finish
    app_entity.update_in(cx, |app, window, cx| {
        app.open_clone_wizard(window, cx);
        app.modal_input_1
            .update(cx, |s, cx| s.set_value(remote_url.clone(), window, cx));
        app.probe_clone_remote_branches_async(cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        if let ActiveModal::CloneRepo(st) = &app.modal {
            assert!(
                !st.discovered_branches.is_empty(),
                "Live probe must discover Bitbucket branches"
            );
        } else {
            panic!("expected CloneRepo wizard");
        }
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.set_clone_wizard_step(CloneStep::Selection, window, cx);
        app.set_clone_wizard_step(CloneStep::LocalDirectory, window, cx);
        let parent_s = clone_parent.path().to_string_lossy().into_owned();
        app.modal_input_2
            .update(cx, |s, cx| s.set_value(parent_s, window, cx));
    });
    app_entity.read_with(cx, |app, cx| {
        assert_eq!(
            app.modal_input_3.read(cx).value().as_ref(),
            "testfinder",
            "Live Bitbucket URL must auto-derive directory name `testfinder`"
        );
    });

    app_entity.update(cx, |app, cx| {
        app.finish_clone_wizard(cx);
    });
    cx.run_until_parked();

    // 2. Verify cloned repo opened and dynamic window title shows `testfinder` & version
    let cloned_root = clone_parent.path().join("testfinder");
    assert!(cloned_root.join(".git").is_dir());
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert!(title.contains("testfinder"));
        assert!(title.contains(&format!("v{APP_VERSION}")));
    });

    // 3. Create temp branch, commit via CommitDialog, push to Bitbucket, fetch, and clean up!
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let branch_name = format!("pf-live-ui-{suffix}");
    let repo = app_entity.read_with(cx, |app, _| app.active_tab().unwrap().repo.clone());
    repo.config_set_local("user.name", "PathFinder UI Live")
        .unwrap();
    repo.config_set_local("user.email", "ui-live@pathfinder.dev")
        .unwrap();
    repo.create_branch(&branch_name, None, true).unwrap();
    fs::write(
        cloned_root.join(format!("ui_live_{suffix}.txt")),
        format!("ui live test {suffix}\n"),
    )
    .unwrap();

    app_entity.update(cx, |app, cx| {
        app.refresh_active_repo(cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, window, cx| {
        app.open_commit_dialog(cx);
        app.active_tab_mut()
            .unwrap()
            .commit_checked_files
            .insert(format!("ui_live_{suffix}.txt"));
        app.commit_message_input.update(cx, |s, cx| {
            s.set_value(format!("test: live UI commit ({suffix})"), window, cx)
        });
        assert!(app.commit_from_dialog(false, window, cx));
    });
    cx.run_until_parked();

    let br_push = branch_name.clone();
    app_entity.update(cx, |app, cx| {
        app.run_async_git_op(
            "Pushing live branch...",
            "Pushed live branch",
            move |r| {
                r.push(&PushOptions {
                    remote: Some("origin".into()),
                    refspec: Some(br_push),
                    set_upstream: true,
                    ..Default::default()
                })
            },
            cx,
        );
    });
    cx.run_until_parked();

    app_entity.update(cx, |app, cx| {
        app.fetch_all(cx);
    });
    cx.run_until_parked();

    // Cleanup remote branch so testfinder stays clean
    app_entity.update(cx, |app, cx| {
        app.delete_remote_branch(&format!("origin/{branch_name}"), cx);
    });
    cx.run_until_parked();
}
