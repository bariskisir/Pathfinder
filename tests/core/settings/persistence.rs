use crate::foundation::AppSettings;
use crate::foundation::DiffViewMode;
use crate::foundation::ThemePreference;
use pretty_assertions::assert_eq;
use std::fs;
use tempfile::TempDir;

#[test]
fn save_creates_parent_directories_and_roundtrips_whole_settings_object() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("nested").join("preferences.json");
    let settings = AppSettings {
        theme: ThemePreference::Dark,
        language: "tr".to_string(),
        diff_mode: DiffViewMode::Unified,
        telemetry_enabled: false,
        ..Default::default()
    };

    settings.save_to_path(&path).unwrap();

    assert!(path.is_file());
    let leftovers: Vec<_> = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(".settings-"))
        .collect();
    assert!(leftovers.is_empty(), "atomic save must not leave staging files behind");

    let (loaded, unknown) = AppSettings::load_from_path_with_warnings(&path);
    assert_eq!(unknown, Vec::<String>::new());
    assert_eq!(loaded, settings);
}

#[test]
fn missing_file_loads_defaults_without_reporting_unknown_keys() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("missing.json");

    let (loaded, unknown) = AppSettings::load_from_path_with_warnings(&path);

    assert_eq!(loaded, AppSettings::default());
    assert!(unknown.is_empty());
}

#[test]
fn unknown_nested_keys_are_reported_without_dropping_valid_values() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("preferences.json");
    fs::write(
        &path,
        r#"{
            "theme": "dark",
            "telemetry_enabled": false,
            "updates": { "auto_check_on_startup": false, "bogus_flag": true }
        }"#,
    )
    .unwrap();

    let (loaded, unknown) = AppSettings::load_from_path_with_warnings(&path);

    assert_eq!(loaded.theme, ThemePreference::Dark);
    assert!(!loaded.telemetry_enabled);
    assert!(!loaded.updates.auto_check_on_startup);
    assert!(
        unknown.iter().any(|key| key.contains("bogus_flag")),
        "expected nested unknown key to be reported, got {unknown:?}"
    );
}

#[test]
fn repeated_saves_replace_existing_file_contents_atomically() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("preferences.json");
    let first = AppSettings { language: "en".to_string(), ..Default::default() };
    first.save_to_path(&path).unwrap();

    let second = AppSettings { language: "ja".to_string(), ..Default::default() };
    second.save_to_path(&path).unwrap();

    assert_eq!(AppSettings::load_from_path(&path), second);
    let entries: Vec<_> = fs::read_dir(dir.path()).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1, "only preferences.json should remain");
}

#[test]
fn agent_visibility_and_telemetry_support_explicit_preferences() {
    let settings: AppSettings =
        serde_json::from_str(r#"{"telemetry_enabled":true,"toolbar_buttons":{"agents":false}}"#).unwrap();
    assert!(settings.telemetry_enabled);
    assert!(!settings.toolbar_buttons.agents);
    let defaults: AppSettings = serde_json::from_str("{}").unwrap();
    assert!(!defaults.telemetry_enabled);
    assert!(defaults.toolbar_buttons.agents);
}
