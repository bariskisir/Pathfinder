use super::common::prelude::*;

#[gpui_kit::test]
fn test_keyboard_navigation_all_panes_and_input_isolation(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();

    // Seed commits, branches, tags, stashes, and 4 modified files
    for i in 1..=3usize {
        fs::write(
            repo.root().join(format!("src/file_{i}.rs")),
            format!("pub fn f{i}() -> usize {{ {i} }}\n"),
        )
        .unwrap();
        repo.stage_all().unwrap();
        repo.commit(&CommitOptions {
            message: format!("seed commit #{i}"),
            ..Default::default()
        })
        .unwrap();
    }
    repo.create_branch("alpha-branch", None, false).unwrap();
    repo.create_branch("beta-branch", None, false).unwrap();
    repo.create_tag("v1.0.0", None, Some("release 1.0"))
        .unwrap();

    // Two stashes for Journal/Stashes keyboard nav
    for s in 1..=2usize {
        fs::write(
            repo.root().join(format!("stash_tmp_{s}.txt")),
            format!("stash payload {s}\n"),
        )
        .unwrap();
        repo.save_stash(&StashSaveOptions {
            message: Some(format!("nav stash #{s}")),
            include_untracked: true,
            keep_index: false,
            paths: Vec::new(),
        })
        .unwrap();
    }

    // Modify 3 tracked files + add 1 untracked file so Files pane has 4 rows
    fs::write(
        repo.root().join("src/file_1.rs"),
        "pub fn f1() -> usize { 101 }\n",
    )
    .unwrap();
    fs::write(
        repo.root().join("src/file_2.rs"),
        "pub fn f2() -> usize { 202 }\n",
    )
    .unwrap();
    fs::write(
        repo.root().join("src/file_3.rs"),
        "pub fn f3() -> usize { 303 }\n",
    )
    .unwrap();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"changed\"); }\n",
    )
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
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 1. Files pane: click file-row-0 -> Up/Down/End/Home update selected_files & reload diff
    let row0 = cx
        .debug_bounds("file-row-0")
        .expect("file-row-0 bounds must exist");
    cx.simulate_mouse_move(row0.center(), None, Default::default());
    cx.simulate_click(row0.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    let first_file = app_entity.read_with(cx, |app, _| {
        assert_eq!(app.focused_pane, FocusedPane::Files);
        app.active_tab().unwrap().selected_files[0].clone()
    });

    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let second_file = app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        let sel = tab.selected_files[0].clone();
        assert_ne!(
            sel, first_file,
            "Down arrow in Files must advance selection"
        );
        assert!(
            !tab.current_diffs.is_empty(),
            "Moving selection in Files must reload active diff"
        );
        sel
    });

    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    let last_file = app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().selected_files[0].clone()
    });
    assert_ne!(
        last_file, second_file,
        "End key in Files must jump to last row"
    );

    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().selected_files[0],
            first_file,
            "Home key in Files must jump back to first row"
        );
    });

    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().selected_files[0],
            first_file,
            "Up arrow in Files must move back to first row"
        );
    });
    super::keyboard_nav_panes::verify_file_enter_input_branches_journal(
        &app_entity,
        &first_file,
        cx,
    );
    super::keyboard_nav_graphs::verify_stashes_log_and_workflow_nav(&app_entity, cx);
}
