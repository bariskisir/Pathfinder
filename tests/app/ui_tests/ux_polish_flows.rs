use super::common::prelude::*;
use crate::foundation::DiffViewMode;
use crate::git::StashSaveOptions;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_in_place_compare_edit_stash_inspector_no_welcome_flash_and_repo_sort(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/a.rs"), "let a = 1;\n").unwrap();
    fs::write(repo.root().join("src/b.rs"), "let b = 2;\n").unwrap();
    repo.stage_files(&["src/a.rs".into(), "src/b.rs".into()]).unwrap();
    repo.commit(&CommitOptions { message: "seed two files".into(), ..Default::default() }).unwrap();

    fs::write(repo.root().join("src/a.rs"), "let a = 100;\n").unwrap();
    fs::write(repo.root().join("src/b.rs"), "let b = 200;\n").unwrap();
    repo.save_stash(&StashSaveOptions {
        message: Some("two file stash".into()),
        include_untracked: false,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();

    let long_line = format!("let very_long = \"{}\";\n", "x".repeat(160));
    fs::write(repo.root().join("src/a.rs"), &long_line).unwrap();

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
        settings.diff_word_wrap = false;
        settings.register_repo(repo_dir.path().to_path_buf());
        PathFinderApp::new(settings, settings_path, Some(repo_dir.path().to_path_buf()), window, cx)
    });

    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(
        vcx.debug_bounds("pane-repositories").is_some(),
        "Workspace Repositories pane must render immediately when saved repos exist (no Welcome flash)"
    );
    draw(vcx);

    let orig_diff_path = app.read_with(vcx, |a, _| {
        a.active_tab().and_then(|t| t.current_diffs.first().map(|d| d.display_path().to_string()))
    });
    let st_tab = vcx.debug_bounds("rl-stashes").expect("rl-stashes");
    vcx.simulate_click(st_tab.center(), Default::default());
    draw(vcx);

    let st0 = vcx.debug_bounds("st-0").expect("st-0");
    vcx.simulate_click(st0.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.previewing_stash.as_deref(), Some("stash@{0}"));
        assert_eq!(
            tab.current_diffs.first().map(|d| d.display_path().to_string()),
            orig_diff_path,
            "Single-clicking a stash must not hijack Changes pane"
        );
        assert_eq!(a.modal, ActiveModal::None);
    });

    let st0 = vcx.debug_bounds("st-0").expect("st-0");
    simulate_double_click(vcx, st0.center());
    draw(vcx);
    assert!(
        vcx.debug_bounds("si-files").is_some(),
        "Double-clicking a stash must open multi-file Stash Inspector"
    );
    assert!(vcx.debug_bounds("si-f-0").is_some());
    assert!(vcx.debug_bounds("si-f-1").is_some());
    assert!(vcx.debug_bounds("si-diff-box").is_some());
    let close_x = vcx.debug_bounds("modal-close-x").expect("modal-close-x");
    vcx.simulate_click(close_x.center(), Default::default());
    draw(vcx);

    app.update(vcx, |a, cx| {
        a.open_file_compare(Some("src/a.rs".into()), cx);
    });
    draw(vcx);
    draw(vcx);
    app.update_in(vcx, |a, w, cx| {
        a.start_file_compare_edit_at_line(Some(1), w, cx);
    });
    draw(vcx);
    assert!(vcx.debug_bounds("file-compare-edit-body").is_some());
    let ed_bounds = vcx.debug_bounds("fc-right-editor").expect("fc-right-editor");
    assert!(
        f32::from(ed_bounds.size.height) <= 20.0,
        "Inline editor must match compact 18px line height without vertical overflow, got {:?}",
        ed_bounds.size.height
    );
    assert!(
        vcx.debug_bounds("file-compare-overview-ruler").is_some(),
        "Overview ruler must stay visible during in-place editing"
    );
    assert!(
        vcx.debug_bounds("fc-gutter-stage-0").is_some(),
        "Per-block gutter buttons & Bezier diff must stay visible during in-place editing"
    );
}

#[gpui_kit::test]
fn test_stash_context_copies_message_and_compares_head_without_writes(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let path = repo.root().join("note.txt");
    fs::write(&path, "base\n").unwrap();
    repo.stage_files(&["note.txt".into()]).unwrap();
    let head = repo.commit(&CommitOptions { message: "add note".into(), ..Default::default() }).unwrap();
    fs::write(&path, "stash version\n").unwrap();
    repo.save_stash(&StashSaveOptions { message: Some("saved note".into()), ..Default::default() }).unwrap();
    let stash_hash = repo.list_stashes().unwrap()[0].hash.clone();
    fs::write(&path, "staged version\n").unwrap();
    repo.stage_files(&["note.txt".into()]).unwrap();
    fs::write(&path, "working version\n").unwrap();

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
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    draw(vcx);
    let tab = vcx.debug_bounds("rl-stashes").expect("Stashes pane tab");
    vcx.simulate_click(tab.center(), Default::default());
    draw(vcx);
    let index = fs::read(repo.root().join(".git/index")).unwrap();

    for item in ["ctx-st-copy-message", "ctx-st-compare-head"] {
        let row = vcx.debug_bounds("st-0").expect("stash row").center();
        vcx.simulate_mouse_move(row, None, Default::default());
        vcx.simulate_mouse_down(row, MouseButton::Right, Default::default());
        vcx.simulate_mouse_up(row, MouseButton::Right, Default::default());
        draw(vcx);
        let entry = vcx.debug_bounds(item).expect("stash context menu item").center();
        vcx.simulate_click(entry, Default::default());
        draw(vcx);
    }

    assert_eq!(vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(), Some("saved note"));
    app.read_with(vcx, |a, _| {
        let crate::state::ActiveSpecialView::CompareDiff { base_ref, target_ref, diffs, .. } =
            &a.active_tab().unwrap().special_view
        else {
            panic!("expected stash comparison");
        };
        assert_eq!(base_ref, "HEAD");
        assert_eq!(target_ref, &stash_hash);
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].display_path(), "note.txt");
    });
    app.update(vcx, PathFinderApp::close_special_view);
    draw(vcx);
    let journal = vcx.debug_bounds("rl-journal").expect("Journal pane tab");
    vcx.simulate_click(journal.center(), Default::default());
    draw(vcx);
    let commit = vcx.debug_bounds("jrn-0").expect("current commit row");
    vcx.simulate_click(commit.center(), Default::default());
    draw(vcx);
    let tab = vcx.debug_bounds("rl-stashes").expect("Stashes pane tab");
    vcx.simulate_click(tab.center(), Default::default());
    draw(vcx);
    let row = vcx.debug_bounds("st-0").expect("stash row").center();
    vcx.simulate_mouse_move(row, None, Default::default());
    vcx.simulate_mouse_down(row, MouseButton::Right, Default::default());
    vcx.simulate_mouse_up(row, MouseButton::Right, Default::default());
    draw(vcx);
    let entry = vcx.debug_bounds("ctx-st-compare-selected").expect("selected-commit comparison");
    vcx.simulate_click(entry.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            &a.active_tab().unwrap().special_view,
            crate::state::ActiveSpecialView::CompareDiff { base_ref, target_ref, .. }
                if base_ref == &head && target_ref == &stash_hash
        ));
    });
    assert_eq!(repo.journal(1).unwrap()[0].commit.hash, head);
    assert_eq!(fs::read(repo.root().join(".git/index")).unwrap(), index);
    assert_eq!(fs::read_to_string(&path).unwrap(), "working version\n");
    assert_eq!(repo.list_stashes().unwrap()[0].hash, stash_hash);
}
