use super::common::prelude::*;

#[gpui_kit::test]
fn test_dynamic_100_commit_paging_view_switch_unload_reload_and_virtualized_diff(
    cx: &mut TestAppContext,
) {
    // 1. Build a real 235-commit repository via git fast-import in milliseconds
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let repo = GitRepository::init(dir.path(), Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "Pager Tester").unwrap();
    repo.config_set_local("user.email", "pager@pathfinder.dev")
        .unwrap();

    let mut fi = String::new();
    for i in 1..=235usize {
        let payload = format!("pub const REV: usize = {i};\n");
        let msg = format!("commit #{i}");
        fi.push_str(&format!(
            "commit refs/heads/main\nmark :{i}\ncommitter Pager Tester <pager@pathfinder.dev> {} +0000\ndata {}\n{msg}\nM 100644 inline src/rev.rs\ndata {}\n{payload}\n",
            1_700_000_000 + i * 10,
            msg.len(),
            payload.len()
        ));
    }
    let mut child = std::process::Command::new(repo.runner().git_executable())
        .args(["fast-import", "--quiet"])
        .current_dir(repo.root())
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(child.stdin.as_mut().unwrap(), fi.as_bytes()).unwrap();
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["checkout", "-f", "main"],
        ))
        .unwrap();

    // Add a 2,500-line modified Rust file to verify virtualized diff renders effortlessly
    let mut big_code = String::with_capacity(80_000);
    for i in 0..2500usize {
        big_code.push_str(&format!(
            "pub fn func_{i}() -> usize {{ {i} }} // line {i}\n"
        ));
    }
    fs::write(repo.root().join("src/rev.rs"), &big_code).unwrap();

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
            Some(dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // 2. In WorkingTree: log_commits MUST NOT be preloaded in background!
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(app.perspective, Perspective::WorkingTree);
        assert!(
            tab.log_commits.is_empty(),
            "WorkingTree must NOT preload log_commits in the background"
        );
        assert!(
            tab.reflog_entries.is_empty(),
            "WorkingTree must NOT preload reflog in the background"
        );
    });

    // Render 2,500-line virtualized diff in BOTH Unified and Split modes cleanly & fast
    for mode in [DiffViewMode::Unified, DiffViewMode::Split] {
        app_entity.update(cx, |app, cx| {
            app.toggle_diff_view_mode(mode, cx);
        });
        let t0 = Instant::now();
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        assert!(
            t0.elapsed().as_secs_f32() < 3.0,
            "Virtualized 2500-line diff render ({mode:?}) must stay responsive"
        );
    }

    // 3. Switch to LogGraph -> freshly loads ONLY 100 commits (page 1: 1..=100)
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::LogGraph, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_page_offset, 0);
        assert_eq!(tab.log_commits.len(), LOG_PAGE_SIZE);
        assert_eq!(tab.log_commits[0].subject, "commit #235");
        assert!(tab.log_has_more);
    });

    // 4. Click REAL `log-page-next` -> advances to page 2 (101..=200), STILL strictly 100 commits!
    let next_btn = cx
        .debug_bounds("log-page-next")
        .expect("LogGraph must render Next 100 paging button");
    cx.simulate_mouse_move(next_btn.center(), None, Default::default());
    cx.simulate_click(next_btn.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_page_offset, 100);
        assert_eq!(
            tab.log_commits.len(),
            100,
            "Dynamic paging must keep strictly 100 commits in memory, never accumulating 200+"
        );
        assert_eq!(tab.log_commits[0].subject, "commit #135");
        assert!(tab.log_has_more);
    });

    // 5. Click REAL `log-page-next` -> page 3 (201..=235), 35 commits, has_more = false
    let next_btn2 = cx.debug_bounds("log-page-next").unwrap();
    cx.simulate_mouse_move(next_btn2.center(), None, Default::default());
    cx.simulate_click(next_btn2.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_page_offset, 200);
        assert_eq!(tab.log_commits.len(), 35);
        assert!(!tab.log_has_more);
    });
    super::log_paging_steps::verify_prev_first_unload_workflow_and_browse(&app_entity, cx);
}
