use super::common::prelude::*;
use crate::foundation::{ChangesScope, ToolbarButtonsVisibility, WorkingTreeJournalPosition};
use crate::state::FilesStatusFilter;

fn init_parity_app<'a>(
    cx: &'a mut TestAppContext,
    repo_dir: &TempDir,
) -> (gpui_kit::Entity<PathFinderApp>, &'a mut gpui_kit::VisualTestContext, TempDir) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });

    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), Some(repo_dir.path().to_path_buf()), window, cx)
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
            let theme = gpui_kit::component::theme::Theme::global(cx);
            assert_eq!(theme.font_family, gpui_kit::Font::default().family);
            assert_eq!(theme.mono_font_family, theme.font_family);
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_files_filter_changes_scope_and_single_file_stage(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    fs::write(repo_dir.path().join("src/main.rs"), "fn main() {\n    let updated = true;\n}\n").unwrap();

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
        assert!(matches!(tab.special_view, ActiveSpecialView::Investigate { .. }));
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
        assert!(matches!(app_entity.read(cx).modal, ActiveModal::ReviewConfigure { .. }));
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
        assert!(matches!(tab.special_view, ActiveSpecialView::ReviewBoard { .. }));
        window.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_classic_closed_repo_icons_collapsed_dirs_and_index_editor_highlighting(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::create_dir_all(repo_dir.path().join("src/nested")).unwrap();
    fs::write(repo_dir.path().join("src/nested/leaf.rs"), "pub fn leaf() {}\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions { message: "add nested file".into(), ..Default::default() }).unwrap();

    let (closed_dir, _closed_repo) = create_temp_git_repo();
    let cfg_path = closed_dir.path().join(".git/config");
    let mut cfg = fs::read_to_string(&cfg_path).unwrap();
    cfg.push_str("\n[remote \"origin\"]\n\turl = git@github.com:octocat/Spoon-Knife.git\n");
    fs::write(&cfg_path, cfg).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });

    let closed_path = closed_dir.path().to_path_buf();
    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.register_repo(repo_dir.path().to_path_buf());
        settings.register_repo(closed_path.clone());
        PathFinderApp::new(settings, settings_path.clone(), Some(repo_dir.path().to_path_buf()), window, cx)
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
        assert!(matches!(tab.special_view, ActiveSpecialView::IndexEditor { .. }));
        assert_eq!(app.code_editor_input.read(cx).language_name().as_ref(), "src/main.rs");
        window.draw(cx).clear(cx);
    });
}

#[path = "file_menus.rs"]
mod file_menus;

#[path = "../history/integration.rs"]
mod integration;
