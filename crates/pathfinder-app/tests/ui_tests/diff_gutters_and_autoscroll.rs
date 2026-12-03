use super::common::prelude::*;
use pathfinder_core::DiffViewMode;

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("missing debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_file_compare_autoscroll_inline_gutters_and_index_editor(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let mut base_lines: Vec<String> = (1..=90).map(|i| format!("let v{i} = {i};")).collect();
    let base_text = format!("{}\n", base_lines.join("\n"));
    fs::write(repo.root().join("src/long.rs"), &base_text).unwrap();
    repo.stage_files(&["src/long.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "add long file".into(),
        ..Default::default()
    })
    .unwrap();

    // Modify line 65 and add a pure addition after line 75 so first change is far below fold.
    base_lines[64] = "let v65 = 6500;".into();
    base_lines.insert(75, "let extra = 999;".into());
    let modified_text = format!("{}\n", base_lines.join("\n"));
    fs::write(repo.root().join("src/long.rs"), &modified_text).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.diff_mode = DiffViewMode::Split;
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

    // 1. Changes Split View renders inline `»` / `«` gutter buttons on change block 0
    assert!(vcx.debug_bounds("ch-gutter-revert-0").is_some());
    assert!(vcx.debug_bounds("ch-gutter-stage-0").is_some());

    // 2. Double-click modified file -> File Compare auto-scrolls directly to Change #1 (line 65)
    let row0 = vcx.debug_bounds("file-row-0").expect("file-row-0");
    simulate_double_click(vcx, row0.center());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    assert!(
        vcx.debug_bounds("fc-gutter-stage-0").is_some(),
        "File Compare must auto-scroll so first change gutter button is immediately visible"
    );
    assert!(vcx.debug_bounds("fc-gutter-revert-0").is_some());

    // 3. Click `«` on block 0 -> stages ONLY line 65 (line 75 addition stays unstaged!)
    click_sel(vcx, "fc-gutter-stage-0");
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(tab.status.staged_count() >= 1);
        assert!(tab.status.unstaged_count() >= 1);
    });

    // 4. Click `×` on remaining pure-addition block -> discards added line on disk
    click_sel(vcx, "fc-gutter-revert-0");
    let on_disk = fs::read_to_string(repo.root().join("src/long.rs")).unwrap();
    assert!(on_disk.contains("let v65 = 6500;"));
    assert!(!on_disk.contains("let extra = 999;"));
    click_sel(vcx, "fc-close");

    // 5. Index Editor always opens 3-pane with seamless editor and `»` / `×` / `«` gutters
    app.update_in(vcx, |a, w, cx| {
        a.select_file("src/long.rs".into(), false, cx);
        a.open_index_editor(w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(vcx.debug_bounds("index-editor-view").is_some());
    assert!(vcx.debug_bounds("ie-index-editor").is_some());
    assert!(vcx.debug_bounds("ie-copy-head-to-index").is_some());
    assert!(vcx.debug_bounds("ie-clear-index").is_some());
    assert!(vcx.debug_bounds("ie-copy-wt-to-index").is_some());

    // Click `»` (HEAD -> Index) and verify editor receives original HEAD text
    click_sel(vcx, "ie-copy-head-to-index");
    app.read_with(vcx, |a, cx| {
        assert!(
            a.code_editor_input
                .read(cx)
                .value()
                .contains("let v65 = 65;")
        );
    });
    // Click `×` (Clear Index) -> empties editor
    click_sel(vcx, "ie-clear-index");
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.code_editor_input.read(cx).value(), "");
    });
    // Click `«` (WT -> Index) -> copies working-tree text back into middle editor
    click_sel(vcx, "ie-copy-wt-to-index");
    app.read_with(vcx, |a, cx| {
        assert!(
            a.code_editor_input
                .read(cx)
                .value()
                .contains("let v65 = 6500;")
        );
    });
}
