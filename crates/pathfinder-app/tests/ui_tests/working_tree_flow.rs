use super::common::prelude::*;

#[gpui_kit::test]
fn test_working_tree_workflow_staging_commit_perspectives_and_special_views(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    let (repo_dir_2, _repo2) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    // Create a local modification
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() {\n    println!(\"PathFinder\");\n}\n",
    )
    .unwrap();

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

    // Verify repo loaded asynchronously, file detected, diff populated, directory tree built,
    // and newly added repository starts with its directory tree collapsed by default!
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.tabs.len(), 1);
        assert!(
            !app.active_repo_dirs_expanded,
            "Newly added repo must start with directory tree collapsed"
        );
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.status.unstaged_count(), 1);
        assert_eq!(tab.selected_files, vec!["src/main.rs"]);
        assert_eq!(tab.current_diffs.len(), 1);
        assert!(!tab.dir_tree.children.is_empty());
    });

    // Stage file asynchronously, switch diff scope, enter commit message, and commit
    app_entity.update_in(cx, |app, _, cx| {
        app.stage_selected_files(cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        app.set_diff_scope(DiffScope::IndexVsHead, cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, window, cx| {
        assert_eq!(app.active_tab().unwrap().current_diffs.len(), 1);
        app.commit_message_input.update(cx, |s, cx| {
            s.set_value("feat: print PathFinder", window, cx)
        });
        app.commit_from_panel(false, window, cx);
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.status.staged_count(), 0);
        assert_eq!(tab.status.unstaged_count(), 0);
        assert_eq!(tab.journal.len(), 2);
        assert_eq!(tab.journal[0].commit.subject, "feat: print PathFinder");
        assert!(!app.runner.output_log().is_empty());
    });

    // Verify LogQuery pagination (`skip` + `log_total_count`) against real Git repo
    let total = repo
        .log_total_count(&LogQuery {
            all_refs: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(total, 2);
    let page2 = repo
        .log(&LogQuery {
            all_refs: true,
            max_count: 1,
            skip: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page2.len(), 1);
    assert_eq!(page2[0].subject, "initial commit");

    // Exercise Blame, Index Editor, Reflog, Perspectives, Preferences modal, and Multi-Repo tabs
    app_entity.update_in(cx, |app, _, cx| {
        app.open_blame(Some("src/main.rs".into()), None, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::Blame { .. }
        ));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.select_file("src/main.rs".into(), false, cx);
        app.open_index_editor(window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::IndexEditor { .. }
        ));
    });

    app_entity.update_in(cx, |app, _, cx| {
        app.open_reflog(cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::Reflog { .. }
        ));
    });

    app_entity.update_in(cx, |app, _, cx| {
        app.set_perspective(Perspective::Workflow, cx);
        assert_eq!(app.perspective, Perspective::Workflow);

        app.set_perspective(Perspective::LogGraph, cx);
        assert_eq!(app.perspective, Perspective::LogGraph);
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));

        app.modal = ActiveModal::Preferences(PrefsTab::Appearance);
        assert_eq!(app.modal, ActiveModal::Preferences(PrefsTab::Appearance));

        app.open_repository_path(repo_dir_2.path().to_path_buf(), cx)
            .unwrap();
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.active_tab_idx, 0);
        assert_eq!(app.settings.open_tabs.len(), 1);
        assert!(!app.active_repo_dirs_expanded);

        app.close_tab(0, cx);
        assert!(app.tabs.is_empty());
        assert_eq!(app.active_tab_idx, 0);
        assert!(app.settings.open_tabs.is_empty());
    });
}
