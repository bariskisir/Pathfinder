use crate::foundation::settings::SavedFileFilter;
use crate::foundation::{
    AppSettings, DiffViewMode, LOW_LEVEL_PROPERTIES, SETTINGS_SCHEMA_VERSION, ThemePreference, WindowBoundsState,
};
use pretty_assertions::assert_eq;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[test]
fn window_bounds_clamp_recovers_offscreen_and_preserves_valid_monitors() {
    let displays = vec![(0.0, 0.0, 1920.0, 1080.0), (1920.0, 0.0, 2560.0, 1440.0)];

    let on_second = WindowBoundsState { x: 2000.0, y: 120.0, width: 1400.0, height: 900.0, maximized: true };
    let clamped = on_second.clamp_to_displays(&displays);
    assert_eq!(clamped, on_second);

    let offscreen = WindowBoundsState { x: -4000.0, y: -2000.0, width: 1200.0, height: 800.0, maximized: false };
    let recovered = offscreen.clamp_to_displays(&[(0.0, 0.0, 1920.0, 1080.0)]);
    assert!(recovered.x >= 0.0 && recovered.x + recovered.width <= 1920.0);
    assert!(recovered.y >= 0.0 && recovered.y + recovered.height <= 1080.0);
}

#[test]
fn save_and_load_roundtrip_preserves_entire_settings_object() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("nested").join("preferences.json");

    let mut settings = AppSettings {
        theme: ThemePreference::Dark,
        language: "tr".to_string(),
        diff_mode: DiffViewMode::Unified,
        diff_compact: false,
        diff_word_wrap: false,
        ignore_whitespace: true,
        allow_force_push: true,
        ..Default::default()
    };
    settings.pane_visibility.output = true;
    settings.register_repo(PathBuf::from("/repos/pathfinder"));
    settings.toggle_favorite(Path::new("/repos/pathfinder"));
    settings.assign_repo_group(Path::new("/repos/pathfinder"), "Work");
    settings.record_commit_message("feat: initial release");
    settings.saved_file_filters.push(SavedFileFilter { pattern: String::from(r"\.rs$"), regex: true });

    settings.save_to_path(&file).unwrap();
    let (loaded, unknown_keys) = AppSettings::load_from_path_with_warnings(&file);

    assert_eq!(unknown_keys, Vec::<String>::new());
    assert_eq!(loaded, settings);
}

#[test]
fn legacy_settings_json_defaults_new_fields_and_reports_unknown_keys() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("preferences.json");
    fs::write(&file, r#"{"language": "tr", "diff_mode": "unified", "misspelled_legacy_key": true}"#).unwrap();

    let (loaded, unknown) = AppSettings::load_from_path_with_warnings(&file);
    assert_eq!(unknown, vec!["misspelled_legacy_key".to_string()]);
    assert_eq!(loaded.language, "tr");
    assert_eq!(loaded.diff_mode, DiffViewMode::Unified);
    assert_eq!(loaded.schema_version, SETTINGS_SCHEMA_VERSION);
    assert!(loaded.diff_compact);
    assert!(loaded.diff_word_wrap);
    assert!(!loaded.telemetry_enabled);
    assert!(loaded.saved_file_filters.is_empty());

    fs::write(&file, r#"{"language": "de"}"#).unwrap();
    let loaded_split = AppSettings::load_from_path(&file);
    assert_eq!(loaded_split.language, "de");
    assert_eq!(loaded_split.diff_mode, DiffViewMode::Split);
    assert!(loaded_split.diff_compact);
    assert!(loaded_split.diff_word_wrap);
    assert!(!loaded_split.allow_force_push);
}

#[test]
fn corrupted_json_falls_back_cleanly_to_default() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("preferences.json");
    fs::write(&file, "{ not valid json !!!").unwrap();

    let loaded = AppSettings::load_from_path(&file);
    assert_eq!(loaded, AppSettings::default());
}

#[test]
fn checked_in_settings_schema_matches_generated() {
    let schema_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs").join("schemas").join("settings.schema.json");
    let expected = AppSettings::json_schema_pretty().unwrap();
    let actual = fs::read_to_string(&schema_path)
        .expect("docs/schemas/settings.schema.json missing; run `just write-config-schema`")
        .replace("\r\n", "\n");
    assert_eq!(actual, expected, "docs/schemas/settings.schema.json drifted; run `just write-config-schema`");
}

#[test]
fn default_settings_snapshot() {
    let mut settings = AppSettings::default();
    settings.external_tools.clear();
    insta::assert_json_snapshot!("default_app_settings", settings);
}

#[test]
fn repo_registration_and_groups_work_cleanly() {
    let mut settings = AppSettings::default();
    let p1 = PathBuf::from("/a/repo1");
    let p2 = PathBuf::from("/a/repo2");

    settings.register_repo(p1.clone());
    settings.toggle_favorite(&p1);
    settings.assign_repo_group(&p1, "Clients");
    settings.register_repo(p2.clone());
    settings.register_repo(p1.clone());

    assert_eq!(settings.recent_repos.len(), 2);
    assert_eq!(settings.recent_repos[0].path, p1);
    assert!(settings.recent_repos[0].favorite);
    assert_eq!(settings.recent_repos[0].group.as_deref(), Some("Clients"));
    assert!(settings.open_tabs.is_empty());

    settings.set_active_open_repo(p1.clone());
    assert_eq!(settings.open_tabs, vec![p1.clone()]);
    settings.set_active_open_repo(p2.clone());
    assert_eq!(settings.open_tabs, vec![p2.clone()]);

    settings.remove_repo_group("Clients");
    assert_eq!(settings.recent_repos[0].group.as_deref(), Some("Repositories"));

    assert!(settings.rename_repo(&p1, "  My Primary Repo  "));
    assert_eq!(settings.recent_repos[0].name, "My Primary Repo");
    assert!(!settings.rename_repo(&p1, "   "));

    settings.remove_repo(&p1);
    assert_eq!(settings.recent_repos.len(), 1);
    assert_eq!(settings.open_tabs, vec![p2]);
}

#[test]
fn ordered_repos_places_starred_first_then_insertion_order_with_newest_at_bottom() {
    let mut settings = AppSettings::default();
    let p1 = PathBuf::from("/repos/alpha");
    let p2 = PathBuf::from("/repos/beta");
    let p3 = PathBuf::from("/repos/gamma");

    settings.register_repo(p1.clone());
    settings.register_repo(p2.clone());
    settings.register_repo(p3.clone());
    settings.register_repo(p1.clone());

    let paths = |s: &AppSettings| s.ordered_repos().into_iter().map(|r| r.path).collect::<Vec<_>>();
    assert_eq!(paths(&settings), vec![p1.clone(), p2.clone(), p3.clone()]);

    settings.toggle_favorite(&p3);
    assert_eq!(paths(&settings), vec![p3.clone(), p1.clone(), p2.clone()]);

    settings.toggle_favorite(&p2);
    assert_eq!(paths(&settings), vec![p2.clone(), p3.clone(), p1.clone()]);

    settings.toggle_favorite(&p3);
    assert_eq!(paths(&settings), vec![p2, p1, p3]);
}

#[test]
fn low_level_properties_catalog_is_unique_sorted_and_clean() {
    assert!(
        LOW_LEVEL_PROPERTIES.len() >= 250,
        "expected comprehensive low-level properties catalog, got {}",
        LOW_LEVEL_PROPERTIES.len()
    );
    let mut keys = HashSet::new();
    let mut prev: Option<&str> = None;
    for spec in LOW_LEVEL_PROPERTIES {
        assert!(keys.insert(spec.key), "duplicate low-level property key: {}", spec.key);
        if let Some(p) = prev {
            assert!(p <= spec.key, "low-level properties must be sorted: `{p}` came before `{}`", spec.key);
        }
        prev = Some(spec.key);
        assert!(!spec.key.is_empty(), "empty key in low-level property catalog");
    }
}

#[test]
fn fresh_preferences_are_independent_of_the_legacy_file() {
    let folder = tempfile::tempdir().unwrap();
    let legacy = folder.path().join("settings.json");
    let original = br#"{"reopen_last_repos":true,"double_click_stages":true}"#;
    std::fs::write(&legacy, original).unwrap();
    let path = folder.path().join(AppSettings::default_file_path().file_name().unwrap());
    assert_ne!(legacy, path);
    let mut settings = AppSettings::load_from_path(&path);
    assert!(!settings.double_click_stages);
    assert!(settings.recent_repos.is_empty());
    settings.double_click_stages = true;
    settings.save_to_path(&path).unwrap();
    assert!(AppSettings::load_from_path(&path).double_click_stages);
    assert_eq!(std::fs::read(legacy).unwrap().as_slice(), original);
}
