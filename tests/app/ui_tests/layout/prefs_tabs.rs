use super::common::prelude::*;

#[gpui_kit::test]
fn test_detailed_preferences_all_seven_tabs_and_live_i18n_placeholders(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), Some(repo_dir.path().to_path_buf()), window, cx)
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, window, cx| {
        app.open_preferences_modal(PrefsTab::Appearance, window, cx);
    });
    cx.run_until_parked();

    for tab in [
        PrefsTab::Workspace,
        PrefsTab::Git,
        PrefsTab::StandardWindow,
        PrefsTab::LogWorkingTree,
        PrefsTab::LogOptions,
        PrefsTab::BackgroundCommands,
        PrefsTab::GitExecutable,
        PrefsTab::GitConfig,
        PrefsTab::Authentication,
        PrefsTab::Appearance,
        PrefsTab::Diff,
        PrefsTab::Shortcuts,
        PrefsTab::ExternalTools,
        PrefsTab::DiffTools,
        PrefsTab::ConflictSolvers,
        PrefsTab::Proxy,
        PrefsTab::Telemetry,
        PrefsTab::Updates,
        PrefsTab::LowLevel,
    ] {
        app_entity.update(cx, |app, cx| {
            app.modal = ActiveModal::Preferences(tab);
            cx.notify();
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
    }

    app_entity.update(cx, |app, cx| {
        app.settings.ui_scale_percent = 110;
        app.settings.scrollbar_always_visible = false;
        app.settings.default_pull_mode = DefaultPullMode::Rebase;
        app.settings.pull_autostash = false;
        app.settings.fetch_prune = false;
        app.settings.fetch_tags = false;
        app.settings.commit_subject_limit = 50;
        app.settings.max_diff_lines = 8_000;
        app.settings.pane_visibility.commit = true;
        app.apply_appearance_prefs(cx);
        app.modal = ActiveModal::None;
    });
    let persisted = AppSettings::load_from_path(&settings_path);
    assert_eq!(persisted.ui_scale_percent, 110);
    assert!(!persisted.scrollbar_always_visible);
    assert_eq!(persisted.default_pull_mode, DefaultPullMode::Rebase);
    assert!(!persisted.pull_autostash);
    assert_eq!(persisted.commit_subject_limit, 50);
    assert_eq!(persisted.max_diff_lines, 8_000);
    assert!(persisted.pane_visibility.commit);

    for (code, expected_pull) in [
        ("en", "Pull"),
        ("tr", "Çek"),
        ("de", "Ziehen"),
        ("fr", "Tirer"),
        ("zh-CN", "拉取"),
        ("ja", "プル"),
        ("es", "Traer"),
    ] {
        app_entity.update_in(cx, |app, window, cx| {
            app.set_language_in_window(code, Some(window), cx);
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        app_entity.read_with(cx, |app, _| {
            assert_eq!(app.catalog.active_code(), code);
            assert_eq!(app.t("toolbar.pull"), expected_pull);
        });
    }

    let menu_keys: Vec<&str> = crate::state::TopMenu::ALL.iter().map(|m| m.i18n_key()).collect();
    insta::assert_json_snapshot!("top_menu_keys", menu_keys);
}
