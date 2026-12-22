use super::common::prelude::*;
use pathfinder_app::state::FilesStatusFilter;
use pathfinder_core::{
    ChangesScope, ToolbarButtonsVisibility, UiFontFamily, WorkingTreeJournalPosition,
};

fn init_parity_app<'a>(
    cx: &'a mut TestAppContext,
    repo_dir: &TempDir,
) -> (
    gpui_kit::Entity<PathFinderApp>,
    &'a mut gpui_kit::VisualTestContext,
    TempDir,
) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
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
    vcx.run_until_parked();
    (app_entity, vcx, settings_dir)
}

#[gpui_kit::test]
fn test_classic_radii_and_ui_font_draw(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            assert_eq!(app.palette.panel_radius_px, 0);
            assert_eq!(app.palette.control_radius_px, 2);
            app.set_ui_font_family(UiFontFamily::Inter, cx);
            assert_eq!(app.settings.ui_font_family, UiFontFamily::Inter);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_files_filter_changes_scope_and_single_file_stage(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    fs::write(
        repo_dir.path().join("src/main.rs"),
        "fn main() {\n    let updated = true;\n}\n",
    )
    .unwrap();

    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.files_status_filter = FilesStatusFilter::Modified;
            app.settings.changes_scope = ChangesScope::WorkingTreeOnly;
            app.settings.changes_group_directories = true;
            cx.notify();
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.stage_single_file("src/main.rs".to_string(), cx);
        });
    });
    vcx.run_until_parked();

    vcx.update(|_window, cx| {
        let app = app_entity.read(cx);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.status.staged_count(), 1);
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.unstage_single_file("src/main.rs".to_string(), cx);
        });
    });
    vcx.run_until_parked();

    vcx.update(|_window, cx| {
        let app = app_entity.read(cx);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.status.unstaged_count(), 1);
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_journal_position_and_compact_toolbar_draw(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.settings.working_tree_journal_position = WorkingTreeJournalPosition::Bottom;
            app.settings.journal_view.show_commit_date = false;
            app.settings.journal_view.show_commit_author = true;
            app.settings.journal_view.show_commit_hash = true;
            app.settings.toolbar_buttons = ToolbarButtonsVisibility::compact_preset();
            assert!(app.settings.toolbar_buttons.pull);
            assert!(!app.settings.toolbar_buttons.fetch);
            cx.notify();
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_investigate_and_review_flows_draw(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|window, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_investigate_view(Some("src/main.rs".to_string()), window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        let app = app_entity.read(cx);
        let tab = app.active_tab().unwrap();
        assert!(matches!(
            tab.special_view,
            ActiveSpecialView::Investigate { .. }
        ));
        window.draw(cx).clear(cx);
    });

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_menu = Some(TopMenu::Review);
            cx.notify();
        });
    });
    vcx.update(|window, cx| {
        assert_eq!(app_entity.read(cx).open_menu, Some(TopMenu::Review));
        window.draw(cx).clear(cx);
    });

    vcx.update(|window, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_review_configure_modal(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        assert!(matches!(
            app_entity.read(cx).modal,
            ActiveModal::ReviewConfigure { .. }
        ));
        window.draw(cx).clear(cx);
    });

    vcx.update(|window, cx| {
        app_entity.update(cx, |app, cx| {
            app.modal = ActiveModal::None;
            app.open_review_board(false, window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        let app = app_entity.read(cx);
        let tab = app.active_tab().unwrap();
        assert!(matches!(
            tab.special_view,
            ActiveSpecialView::ReviewBoard { .. }
        ));
        window.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_classic_closed_repo_icons_collapsed_dirs_and_index_editor_highlighting(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::create_dir_all(repo_dir.path().join("src/nested")).unwrap();
    fs::write(
        repo_dir.path().join("src/nested/leaf.rs"),
        "pub fn leaf() {}\n",
    )
    .unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "add nested file".into(),
        ..Default::default()
    })
    .unwrap();

    // Create a second closed repo with a GitHub remote configured in `.git/config`.
    let (closed_dir, _closed_repo) = create_temp_git_repo();
    let cfg_path = closed_dir.path().join(".git/config");
    let mut cfg = fs::read_to_string(&cfg_path).unwrap();
    cfg.push_str("\n[remote \"origin\"]\n\turl = git@github.com:octocat/Spoon-Knife.git\n");
    fs::write(&cfg_path, cfg).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    let closed_path = closed_dir.path().to_path_buf();
    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.register_repo(repo_dir.path().to_path_buf());
        settings.register_repo(closed_path.clone());
        PathFinderApp::new(
            settings,
            settings_path.clone(),
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    vcx.run_until_parked();

    vcx.update(|window, cx| {
        let app = app_entity.read(cx);
        let canonical_closed = std::fs::canonicalize(&closed_path).unwrap_or(closed_path.clone());
        let resolved_url = app
            .repo_remote_urls
            .get(&closed_path)
            .or_else(|| app.repo_remote_urls.get(&canonical_closed))
            .and_then(|u| u.as_deref());
        assert_eq!(resolved_url, Some("git@github.com:octocat/Spoon-Knife.git"));
        window.draw(cx).clear(cx);
    });

    // Expanding the active repository directory tree keeps nested subdirectories collapsed.
    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.toggle_active_repo_dirs(cx);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        let app = app_entity.read(cx);
        assert!(app.active_repo_dirs_expanded);
        let tab = app.active_tab().unwrap();
        assert!(tab.dir_tree_full_loaded);
        assert!(!tab.expanded_dirs.contains("src"));
        assert!(!tab.expanded_dirs.contains("src/nested"));
        window.draw(cx).clear(cx);
    });

    // Open Index Editor on `src/main.rs` and verify EditorState syntax highlighter language.
    vcx.update(|window, cx| {
        app_entity.update(cx, |app, cx| {
            if let Some(tab) = app.active_tab_mut() {
                tab.selected_files = vec!["src/main.rs".to_string()];
            }
            app.open_index_editor(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        let app = app_entity.read(cx);
        let tab = app.active_tab().unwrap();
        assert!(matches!(
            tab.special_view,
            ActiveSpecialView::IndexEditor { .. }
        ));
        assert_eq!(
            app.code_editor_input.read(cx).language_name().as_ref(),
            "src/main.rs"
        );
        window.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_working_tree_file_context_menu_layout_and_resolve_submenu(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::File {
                    path: "src/main.rs".into(),
                    is_staged: true,
                    is_unstaged: false,
                    is_untracked: false,
                    is_conflict: false,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let ordered_ids = [
        "ctx-f-open",
        "ctx-f-exp",
        "ctx-f-edit",
        "ctx-f-vscode",
        "ctx-f-cmp",
        "ctx-f-hist",
        "ctx-f-blm",
        "ctx-f-investigate",
        "ctx-f-cmt",
        "ctx-f-stg",
        "ctx-f-ustg",
        "ctx-f-idx",
        "ctx-f-ign",
        "ctx-f-stash",
        "ctx-f-ren",
        "ctx-f-cs",
        "ctx-f-resolve",
        "ctx-f-disc",
        "ctx-f-rmc",
        "ctx-f-del",
        "ctx-f-cname",
        "ctx-f-cfull",
        "ctx-f-crel",
        "ctx-f-sel-dir",
        "ctx-f-sel-root",
    ];
    let mut prev_y = -1.0_f32;
    for sel in ordered_ids {
        let bounds = vcx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("expected `{sel}` in file context menu"));
        let y = f32::from(bounds.origin.y);
        assert!(
            y > prev_y,
            "expected `{sel}` (y={y}) below previous item (y={prev_y})"
        );
        prev_y = y;
    }

    let resolve_bounds = vcx.debug_bounds("ctx-f-resolve").unwrap();
    vcx.simulate_mouse_move(resolve_bounds.center(), None, Default::default());
    vcx.simulate_click(resolve_bounds.center(), Default::default());
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    assert!(
        vcx.debug_bounds("ctx-sub-f-resolve").is_some(),
        "clicking `ctx-f-resolve` must open `ctx-sub-f-resolve` flyout"
    );
}

#[gpui_kit::test]
fn test_log_graph_file_context_menu_layout(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.set_perspective(pathfinder_core::Perspective::LogGraph, cx);
            app.open_context_menu(
                ContextMenuTarget::CommitFile {
                    commit_hash: "HEAD".into(),
                    path: "src/main.rs".into(),
                    file_idx: 0,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let ordered_ids = [
        "ctx-f-open",
        "ctx-f-exp",
        "ctx-f-edit",
        "ctx-f-vscode",
        "ctx-f-edit-file",
        "ctx-f-cmp",
        "ctx-f-hist",
        "ctx-f-blm",
        "ctx-f-investigate",
        "ctx-f-cmt",
        "ctx-f-stg",
        "ctx-f-ustg",
        "ctx-f-idx",
        "ctx-f-ign",
        "ctx-f-stash",
        "ctx-f-ren",
        "ctx-f-cs",
        "ctx-f-resolve",
        "ctx-f-toggle-assume",
        "ctx-f-toggle-skip",
        "ctx-f-disc",
        "ctx-f-rmc",
        "ctx-f-del",
        "ctx-f-cname",
        "ctx-f-cfull",
        "ctx-f-crel",
    ];
    let mut prev_y = -1.0_f32;
    for sel in ordered_ids {
        let bounds = vcx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("expected `{sel}` in Log Graph file context menu"));
        let y = f32::from(bounds.origin.y);
        assert!(
            y > prev_y,
            "expected `{sel}` (y={y}) below previous item (y={prev_y})"
        );
        prev_y = y;
    }
    assert!(
        vcx.debug_bounds("ctx-f-sel-dir").is_none(),
        "Log Graph file context menu must not show Select Directory"
    );
    assert!(
        vcx.debug_bounds("ctx-f-sel-root").is_none(),
        "Log Graph file context menu must not show Select Repository Root"
    );
}
