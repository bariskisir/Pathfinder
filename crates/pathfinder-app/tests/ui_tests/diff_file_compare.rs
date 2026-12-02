use super::common::prelude::*;

#[gpui_kit::test]
fn test_default_changes_split_compact_wrap_sidebars_and_file_compare_2pane(
    cx: &mut TestAppContext,
) {
    // Verify defaults in pathfinder-core directly
    let def = AppSettings::default();
    assert_eq!(def.diff_mode, DiffViewMode::Split);
    assert!(def.diff_compact);
    assert!(def.diff_word_wrap);
    assert_eq!(LayoutRatios::default().left_sidebar_px, 170.0);
    assert_eq!(LayoutRatios::default().right_sidebar_px, 190.0);

    let (repo_dir, repo) = create_temp_git_repo();
    // Create a 40-line file with 2 separated hunks + a very long wrapped line
    let mut base_lines: Vec<String> = (1..=40).map(|i| format!("let line_{i} = {i};")).collect();
    fs::write(
        repo.root().join("src/long_file.rs"),
        format!("{}\n", base_lines.join("\n")),
    )
    .unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "seed long_file.rs".into(),
        ..Default::default()
    })
    .unwrap();

    base_lines[2] = format!("let line_3 = \"{}\";", "wrapped_token_".repeat(16));
    base_lines[34] = "let line_35 = 35_000;".to_string();
    fs::write(
        repo.root().join("src/long_file.rs"),
        format!("{}\n", base_lines.join("\n")),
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
            settings_path.clone(),
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 1. Verify default Changes settings (Split + Compact + Word Wrap) & compact sidebar bounds!
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.settings.diff_mode, DiffViewMode::Split);
        assert!(app.settings.diff_compact);
        assert!(app.settings.diff_word_wrap);
        assert_eq!(app.active_tab().unwrap().current_diffs[0].hunks.len(), 2);
    });
    let left_bounds = cx
        .debug_bounds("pane-repositories")
        .expect("pane-repositories must render");
    let right_bounds = cx
        .debug_bounds("pane-journal")
        .expect("pane-journal must render");
    let left_w = f32::from(left_bounds.size.width);
    let right_w = f32::from(right_bounds.size.width);
    assert!(
        (165.0..=195.0).contains(&left_w),
        "Default left Repositories pane width must start at compact minimum ~170px, got {left_w}"
    );
    assert!(
        (185.0..=215.0).contains(&right_w),
        "Default right History pane width must start at compact minimum ~190px, got {right_w}"
    );

    // 2. Click `diff-compact-btn` -> Full File context (1 merged hunk with all 40 lines), then back to Compact!
    let compact_lines = app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().current_diffs[0]
            .hunks
            .iter()
            .map(|h| h.lines.len())
            .sum::<usize>()
    });
    let compact_btn = cx
        .debug_bounds("diff-compact-btn")
        .expect("diff-compact-btn must exist");
    cx.simulate_mouse_move(compact_btn.center(), None, Default::default());
    cx.simulate_click(compact_btn.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let full_lines = app_entity.read_with(cx, |app, _| {
        assert!(!app.settings.diff_compact);
        app.active_tab().unwrap().current_diffs[0]
            .hunks
            .iter()
            .map(|h| h.lines.len())
            .sum::<usize>()
    });
    assert!(
        full_lines > compact_lines,
        "Full File mode must show more context lines than Compact ({full_lines} vs {compact_lines})"
    );
    let compact_btn2 = cx.debug_bounds("diff-compact-btn").unwrap();
    cx.simulate_mouse_move(compact_btn2.center(), None, Default::default());
    cx.simulate_click(compact_btn2.center(), Default::default());
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| app.settings.diff_compact));

    // 3. Click `diff-wrap-btn` -> toggles Word Wrap OFF and back ON cleanly
    let wrap_btn = cx
        .debug_bounds("diff-wrap-btn")
        .expect("diff-wrap-btn must exist");
    cx.simulate_mouse_move(wrap_btn.center(), None, Default::default());
    cx.simulate_click(wrap_btn.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(app_entity.read_with(cx, |app, _| !app.settings.diff_word_wrap));
    let wrap_btn2 = cx.debug_bounds("diff-wrap-btn").unwrap();
    cx.simulate_mouse_move(wrap_btn2.center(), None, Default::default());
    cx.simulate_click(wrap_btn2.center(), Default::default());
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| app.settings.diff_word_wrap));

    // 4. Verify Preferences -> Diff toggles (`pr-split`, `pr-compact`, `pr-wrap`, `pr-ln`)
    app_entity.update_in(cx, |app, window, cx| {
        app.open_preferences_modal(PrefsTab::Diff, window, cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(cx.debug_bounds("pr-split").is_some());
    assert!(cx.debug_bounds("pr-compact").is_some());
    assert!(cx.debug_bounds("pr-wrap").is_some());
    assert!(cx.debug_bounds("pr-ln").is_some());
    let pr_ln = cx.debug_bounds("pr-ln").unwrap();
    cx.simulate_mouse_move(pr_ln.center(), None, Default::default());
    cx.simulate_click(pr_ln.center(), Default::default());
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| !app.settings.show_line_numbers));
    // Re-enable line numbers and close Preferences
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let pr_ln2 = cx.debug_bounds("pr-ln").unwrap();
    cx.simulate_mouse_move(pr_ln2.center(), None, Default::default());
    cx.simulate_click(pr_ln2.center(), Default::default());
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::None;
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    super::diff_file_compare_view::verify_file_compare_view_and_toggles(&app_entity, cx);
}
