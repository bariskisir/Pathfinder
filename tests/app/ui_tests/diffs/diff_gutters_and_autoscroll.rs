use super::common::prelude::*;
use crate::foundation::DiffViewMode;

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("missing debug_bounds `{sel}`")).center();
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
    repo.commit(&CommitOptions { message: "add long file".into(), ..Default::default() }).unwrap();

    base_lines[64] = "let v65 = 6500;".into();
    base_lines.insert(75, "let extra = 999;".into());
    let modified_text = format!("{}\n", base_lines.join("\n"));
    fs::write(repo.root().join("src/long.rs"), &modified_text).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.diff_mode = DiffViewMode::Split;
        PathFinderApp::new(settings, settings_path, Some(repo_dir.path().to_path_buf()), window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    assert!(vcx.debug_bounds("ch-gutter-revert-0").is_some());
    assert!(vcx.debug_bounds("ch-gutter-stage-0").is_some());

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

    click_sel(vcx, "fc-gutter-stage-0");
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(tab.status.staged_count() >= 1);
        assert!(tab.status.unstaged_count() >= 1);
    });

    click_sel(vcx, "fc-gutter-revert-0");
    assert!(fs::read_to_string(repo.root().join("src/long.rs")).unwrap().contains("let extra = 999;"));
    click_sel(vcx, "m-cancel");
    click_sel(vcx, "fc-gutter-revert-0");
    click_sel(vcx, "confirm-line-discard");
    let on_disk = fs::read_to_string(repo.root().join("src/long.rs")).unwrap();
    assert!(on_disk.contains("let v65 = 6500;"));
    assert!(!on_disk.contains("let extra = 999;"));
    click_sel(vcx, "fc-close");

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

    click_sel(vcx, "ie-copy-head-to-index");
    app.read_with(vcx, |a, cx| {
        assert!(a.code_editor_input.read(cx).value().contains("let v65 = 65;"));
    });

    click_sel(vcx, "ie-clear-index");
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.code_editor_input.read(cx).value(), "");
    });

    click_sel(vcx, "ie-copy-wt-to-index");
    app.read_with(vcx, |a, cx| {
        assert!(a.code_editor_input.read(cx).value().contains("let v65 = 6500;"));
    });
}
