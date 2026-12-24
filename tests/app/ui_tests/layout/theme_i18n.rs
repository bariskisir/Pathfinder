use super::common::prelude::*;

#[gpui_kit::test]
fn test_theme_system_default_and_live_dark_light_switching(cx: &mut TestAppContext) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), None, window, cx)
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.settings.theme, ThemePreference::System);
        assert_eq!(app.perspective, Perspective::WorkingTree);
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.settings.theme = ThemePreference::Dark;
        app.refresh_theme(Some(false), Some(window), cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.settings.theme, ThemePreference::Dark);
        assert_eq!(app.palette.mode, ResolvedThemeMode::Dark);
        assert_eq!(app.palette.name, "Dark");
        assert_eq!(app.palette.editor_bg.to_hex(), "#222222");
        assert_eq!(app.palette.sidebar_bg.to_hex(), "#272727");
        assert_eq!(app.palette.accent_blue.to_hex(), "#156CCF");
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.settings.theme = ThemePreference::Light;
        app.refresh_theme(Some(true), Some(window), cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.settings.theme, ThemePreference::Light);
        assert_eq!(app.palette.mode, ResolvedThemeMode::Light);
        assert_eq!(app.palette.name, "Light");
        assert_eq!(app.palette.editor_bg.to_hex(), "#FFFFFF");
        assert_eq!(app.palette.title_bar_bg.to_hex(), "#ECECEC");
        assert_eq!(app.palette.accent_blue.to_hex(), "#146BD2");
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.settings.theme = ThemePreference::System;
        app.refresh_theme(Some(true), Some(window), cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.palette.mode, ResolvedThemeMode::Dark);
    });
    app_entity.update_in(cx, |app, window, cx| {
        app.settings.theme = ThemePreference::System;
        app.refresh_theme(Some(false), Some(window), cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.palette.mode, ResolvedThemeMode::Light);
    });

    let persisted = AppSettings::load_from_path(&settings_path);
    assert_eq!(persisted.theme, ThemePreference::System);
}

#[gpui_kit::test]
fn test_i18n_english_default_and_live_seven_language_switching(cx: &mut TestAppContext) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), None, window, cx)
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.catalog.active_code(), "en");
        assert_eq!(app.t("menu.repository"), "Repository");
        assert_eq!(app.t("git_missing.title"), "System Git Not Found");
        assert!(app.catalog.locale_directory().is_none_or(|dir| dir.is_absolute()));
    });

    let expectations = [
        ("tr", "Depo"),
        ("de", "Repository"),
        ("fr", "Dépôt"),
        ("zh-CN", "仓库"),
        ("ja", "リポジトリ"),
        ("es", "Repositorio"),
    ];
    for (code, expected_repo_menu) in expectations {
        app_entity.update_in(cx, |app, _, cx| {
            app.set_language(code, cx);
        });
        app_entity.read_with(cx, |app, _| {
            assert_eq!(app.catalog.active_code(), code);
            assert_eq!(app.t("menu.repository"), expected_repo_menu);
        });
    }

    let persisted = AppSettings::load_from_path(&settings_path);
    assert_eq!(persisted.language, "es");
}
