use super::common::prelude::*;
use pathfinder_core::DiffViewMode;
use pathfinder_git::StashSaveOptions;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_in_place_compare_edit_stash_inspector_no_welcome_flash_and_repo_sort(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/a.rs"), "let a = 1;\n").unwrap();
    fs::write(repo.root().join("src/b.rs"), "let b = 2;\n").unwrap();
    repo.stage_files(&["src/a.rs".into(), "src/b.rs".into()])
        .unwrap();
    repo.commit(&CommitOptions {
        message: "seed two files".into(),
        ..Default::default()
    })
    .unwrap();

    // Modify BOTH files and stash them so stash@{0} has 2 changed files!
    fs::write(repo.root().join("src/a.rs"), "let a = 100;\n").unwrap();
    fs::write(repo.root().join("src/b.rs"), "let b = 200;\n").unwrap();
    repo.save_stash(&StashSaveOptions {
        message: Some("two file stash".into()),
        include_untracked: false,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();

    // Also modify src/a.rs in working tree so Changes pane has its own active diff.
    let long_line = format!("let very_long = \"{}\";\n", "x".repeat(160));
    fs::write(repo.root().join("src/a.rs"), &long_line).unwrap();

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
        settings.diff_word_wrap = false;
        settings.register_repo(repo_dir.path().to_path_buf());
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });

    // 1. Frame 1 BEFORE background repo load completes: NO Welcome screen flash — workspace
    //    and Repositories sidebar render immediately!
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(
        vcx.debug_bounds("pane-repositories").is_some(),
        "Workspace Repositories pane must render immediately when saved repos exist (no Welcome flash)"
    );
    draw(vcx);

    // 2. Stash single-click ONLY selects stash without hijacking Changes pane;
    //    double-clicking opens full multi-file Stash Inspector showing BOTH files!
    let orig_diff_path = app.read_with(vcx, |a, _| {
        a.active_tab().and_then(|t| {
            t.current_diffs
                .first()
                .map(|d| d.display_path().to_string())
        })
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
            tab.current_diffs
                .first()
                .map(|d| d.display_path().to_string()),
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

    // 3. Open File Compare & activate in-place right editing -> keeps Overview Ruler,
    //    Bezier diff gutter buttons, AND live inline editor all on the exact same screen!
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
    let ed_bounds = vcx
        .debug_bounds("fc-right-editor")
        .expect("fc-right-editor");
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
