use super::common::prelude::*;

#[gpui_kit::test]
fn test_commit_dialog_selective_files_log_picker_and_toolbar_clicks(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/a.rs"), "pub fn a() {}\n").unwrap();
    fs::write(repo.root().join("src/b.rs"), "pub fn b() {}\n").unwrap();
    repo.stage_files(&["src/a.rs".into(), "src/b.rs".into()])
        .unwrap();
    repo.commit(&CommitOptions {
        message: "seed a and b".into(),
        ..Default::default()
    })
    .unwrap();

    // Make a.rs staged, b.rs unstaged modified, and c.rs untracked
    fs::write(repo.root().join("src/a.rs"), "pub fn a() { 1 }\n").unwrap();
    repo.stage_files(&["src/a.rs".into()]).unwrap();
    fs::write(repo.root().join("src/b.rs"), "pub fn b() { 2 }\n").unwrap();
    fs::write(repo.root().join("src/c.rs"), "pub fn c() { 3 }\n").unwrap();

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

    // 1. Click the REAL toolbar Commit button (`tb-commit`) via debug_bounds
    let commit_tb = cx
        .debug_bounds("tb-commit")
        .expect("toolbar Commit button must exist");
    cx.simulate_mouse_move(commit_tb.center(), None, Default::default());
    cx.simulate_click(commit_tb.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.modal, ActiveModal::CommitDialog);
        let checked = &app.active_tab().unwrap().commit_checked_files;
        assert!(
            checked.contains("src/a.rs"),
            "staged file must be pre-checked"
        );
        assert!(
            !checked.contains("src/b.rs"),
            "unstaged file must not be pre-checked when staged files exist"
        );
    });

    // 2. Open SelectCommitMessageFromLog modal and draw it cleanly
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::SelectCommitMessageFromLog;
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 3. Check `src/c.rs` (untracked) alongside `src/a.rs`, leave `src/b.rs` unchecked, commit!
    app_entity.update_in(cx, |app, window, cx| {
        app.modal = ActiveModal::CommitDialog;
        app.active_tab_mut()
            .unwrap()
            .commit_checked_files
            .insert("src/c.rs".into());
        app.commit_message_input.update(cx, |s, cx| {
            s.set_value("feat: commit a and c only", window, cx)
        });
        assert!(app.commit_from_dialog(false, window, cx));
    });
    cx.run_until_parked();

    // Verify `src/a.rs` & `src/c.rs` were committed, while `src/b.rs` remains unstaged!
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.journal[0].commit.subject, "feat: commit a and c only");
        assert_eq!(tab.status.staged_count(), 0);
        assert!(
            tab.status
                .entries
                .iter()
                .any(|e| e.path == "src/b.rs" && e.is_unstaged()),
            "unchecked src/b.rs must remain untouched in working tree"
        );
        assert!(
            !tab.status.entries.iter().any(|e| e.path == "src/c.rs"),
            "checked untracked src/c.rs must be staged and committed"
        );
    });

    // 4. Verify all key toolbar buttons exist with clickable bounds
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    for tb_id in [
        "tb-fetch",
        "tb-pull",
        "tb-sync",
        "tb-push",
        "tb-commit",
        "tb-stage",
        "tb-index-editor",
        "tb-unstage",
        "tb-discard",
        "tb-stash",
        "tb-apply-stash",
        "tb-blame",
        "tb-branch",
        "tb-merge",
        "tb-rebase",
        "tb-refresh",
    ] {
        assert!(
            cx.debug_bounds(tb_id).is_some(),
            "Toolbar button `{tb_id}` must render clickable bounds"
        );
    }
}
