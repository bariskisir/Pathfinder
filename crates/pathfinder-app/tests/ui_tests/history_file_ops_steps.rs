use super::common::prelude::*;

use std::path::Path;

pub fn verify_file_ops_scan_and_filters(
    app_entity: &Entity<PathFinderApp>,
    repo: &GitRepository,
    repo_dir_path: &Path,
    repo_dir_2_path: &Path,
    sha_a: &str,
    cx: &mut VisualTestContext,
) {
    // 2. File ops: Rename, Rollback, Save As, Edit Ignore File, Delete File
    let saved_copy = repo_dir_path.join("saved_main.rs");
    app_entity.update_in(cx, |app, window, cx| {
        app.open_edit_ignore_file_modal(false, window, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update_in(cx, |app, window, cx| {
        app.code_editor_input
            .update(cx, |s, cx| s.set_value("*.tmp\n", window, cx));
        app.save_ignore_file_async(false, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        fs::read_to_string(repo.root().join(".gitignore")).unwrap(),
        "*.tmp\n"
    );

    app_entity.update(cx, |app, cx| {
        app.save_file_at_commit_async("HEAD".into(), "src/main.rs".into(), saved_copy.clone(), cx);
    });
    cx.run_until_parked();
    assert!(saved_copy.is_file());

    app_entity.update(cx, |app, cx| {
        app.rename_file_async("src/b.rs".into(), "src/b_renamed.rs".into(), cx);
    });
    cx.run_until_parked();
    assert!(repo.root().join("src/b_renamed.rs").exists());

    app_entity.update(cx, |app, cx| {
        app.execute_delete_files(vec!["src/b_renamed.rs".into()], cx);
    });
    cx.run_until_parked();
    assert!(!repo.root().join("src/b_renamed.rs").exists());

    // Rollback src/a.rs after modifying it
    fs::write(repo.root().join("src/a.rs"), "broken\n").unwrap();
    app_entity.update(cx, |app, cx| {
        app.rollback_file_to_commit("HEAD".into(), "src/a.rs".into(), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        fs::read_to_string(repo.root().join("src/a.rs"))
            .unwrap()
            .replace("\r\n", "\n"),
        "pub fn a() {}\n"
    );

    // 3. Branch unset upstream + Remote tag delete + Stash rename + Empty stash guard
    app_entity.update(cx, |app, cx| {
        app.unset_upstream_branch("main", cx);
        app.delete_remote_tag("origin", "v0.9.0", cx);
        app.apply_latest_stash(cx);
        app.pop_latest_stash(cx);
    });
    cx.run_until_parked();

    fs::write(repo.root().join("stash_me.txt"), "hi\n").unwrap();
    repo.save_stash(&StashSaveOptions {
        message: Some("before rename".into()),
        include_untracked: true,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();
    app_entity.update(cx, |app, cx| {
        app.rename_stash_async("stash@{0}".into(), "after rename".into(), cx);
    });
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().stashes[0]
            .message
            .contains("after rename")
    }));

    // 4. Scan Repositories modal + Close Other Tabs
    let scan_dir = TempDir::new().unwrap();
    fs::create_dir_all(scan_dir.path().join("proj1/.git")).unwrap();
    fs::create_dir_all(scan_dir.path().join("proj2/.git")).unwrap();
    app_entity.update_in(cx, |app, window, cx| {
        app.open_scan_repos_modal(window, cx);
        app.scan_repos_in_dir_async(scan_dir.path().to_path_buf(), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        if let ActiveModal::ScanRepos { found, .. } = &app.modal {
            assert_eq!(found.len(), 2);
        } else {
            panic!("expected ScanRepos modal");
        }
        app.add_scanned_repos(cx);
        assert_eq!(app.settings.open_tabs.len(), 1);
        app.open_repository_path(repo_dir_2_path.to_path_buf(), cx)
            .unwrap();
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.active_tab_idx, 0);
        assert_eq!(app.settings.open_tabs.len(), 1);
        let keep = app.tabs[0].repo.root().to_path_buf();
        app.close_other_tabs(&keep, cx);
        assert_eq!(app.tabs.len(), 1);
    });

    // 5. Log Graph ref scope filtering & date sort toggle
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::LogGraph, cx);
        app.set_log_ref_scope(LogRefScope::CurrentBranch, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        app.set_log_ref_scope(LogRefScope::SelectedRef("main".into()), cx);
        app.toggle_log_date_order(cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_ref_scope, LogRefScope::SelectedRef("main".into()));
        assert!(tab.log_date_order);
        let _ = sha_a;
    });
}
