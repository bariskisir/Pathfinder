use super::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn defaults_match_specification() {
    let settings = AppSettings::default();
    assert_eq!(settings.theme, ThemePreference::System);
    assert_eq!(settings.language, "en");
    assert_eq!(DiffViewMode::default(), DiffViewMode::Split);
    assert_eq!(settings.diff_mode, DiffViewMode::Split);
    assert!(settings.diff_compact);
    assert!(settings.diff_word_wrap);
    assert_eq!(settings.layout_ratios.left_sidebar_px, 170.0);
    assert_eq!(settings.layout_ratios.right_sidebar_px, 190.0);
    assert_eq!(settings.default_perspective, Perspective::WorkingTree);
    assert_eq!(settings.updates.repo_owner, "bariskisir");
    assert_eq!(settings.updates.repo_name, "pathfinder");
    assert!(settings.updates.auto_check_on_startup);
    assert!(settings.pane_visibility.repositories);
    assert!(settings.pane_visibility.branches);
    assert!(settings.pane_visibility.files);
    assert!(settings.pane_visibility.changes);
    assert!(!settings.pane_visibility.commit);
    assert!(!settings.pane_visibility.output);
    assert_eq!(settings.commit_subject_limit, 72);
    assert!(!settings.allow_force_push);
    assert_eq!(settings.max_diff_lines, 4_000);
    assert!(settings.window_bounds.is_none());
}

#[test]
fn window_bounds_clamp_recovers_offscreen_and_preserves_valid_monitors() {
    let displays = vec![(0.0, 0.0, 1920.0, 1080.0), (1920.0, 0.0, 2560.0, 1440.0)];

    // Valid position on secondary display stays intact
    let on_second = WindowBoundsState {
        x: 2000.0,
        y: 120.0,
        width: 1400.0,
        height: 900.0,
        maximized: true,
    };
    let clamped = on_second.clamp_to_displays(&displays);
    assert_eq!(clamped.x, 2000.0);
    assert_eq!(clamped.y, 120.0);
    assert_eq!(clamped.width, 1400.0);
    assert_eq!(clamped.height, 900.0);
    assert!(clamped.maximized);

    // Disconnected monitor coordinates recover cleanly inside primary display
    let offscreen = WindowBoundsState {
        x: -4000.0,
        y: -2000.0,
        width: 1200.0,
        height: 800.0,
        maximized: false,
    };
    let recovered = offscreen.clamp_to_displays(&[(0.0, 0.0, 1920.0, 1080.0)]);
    assert!(recovered.x >= 0.0 && recovered.x + recovered.width <= 1920.0);
    assert!(recovered.y >= 0.0 && recovered.y + recovered.height <= 1080.0);
}

#[test]
fn save_and_load_roundtrip_preserves_all_fields() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("nested").join("settings.json");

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

    settings.save_to_path(&file).unwrap();
    let loaded = AppSettings::load_from_path(&file);

    assert_eq!(loaded.theme, ThemePreference::Dark);
    assert_eq!(loaded.language, "tr");
    assert_eq!(loaded.diff_mode, DiffViewMode::Unified);
    assert!(!loaded.diff_compact);
    assert!(!loaded.diff_word_wrap);
    assert!(loaded.ignore_whitespace);
    assert!(loaded.allow_force_push);
    assert!(loaded.pane_visibility.output);
    assert_eq!(loaded.recent_repos.len(), 1);
    assert!(loaded.recent_repos[0].favorite);
    assert_eq!(loaded.recent_repos[0].group.as_deref(), Some("Work"));
    assert_eq!(loaded.recent_commit_messages, vec!["feat: initial release"]);
    assert_eq!(loaded.open_tabs, vec![PathBuf::from("/repos/pathfinder")]);
}

#[test]
fn legacy_settings_json_defaults_new_diff_flags_to_true() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, r#"{"language": "tr", "diff_mode": "unified"}"#).unwrap();

    let loaded = AppSettings::load_from_path(&file);
    assert_eq!(loaded.language, "tr");
    assert_eq!(loaded.diff_mode, DiffViewMode::Unified);
    assert!(loaded.diff_compact);
    assert!(loaded.diff_word_wrap);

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
    let file = dir.path().join("settings.json");
    fs::write(&file, "{ not valid json !!!").unwrap();

    let loaded = AppSettings::load_from_path(&file);
    assert_eq!(loaded.theme, ThemePreference::System);
    assert_eq!(loaded.language, "en");
    assert_eq!(loaded.updates.repo_owner, "bariskisir");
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
    assert_eq!(settings.open_tabs.len(), 2);

    settings.remove_repo_group("Clients");
    assert_eq!(
        settings.recent_repos[0].group.as_deref(),
        Some("Repositories")
    );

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
    // Re-opening an existing repo preserves its original insertion position.
    settings.register_repo(p1.clone());

    let paths = |s: &AppSettings| {
        s.ordered_repos()
            .into_iter()
            .map(|r| r.path)
            .collect::<Vec<_>>()
    };
    assert_eq!(paths(&settings), vec![p1.clone(), p2.clone(), p3.clone()]);

    settings.toggle_favorite(&p3);
    assert_eq!(paths(&settings), vec![p3.clone(), p1.clone(), p2.clone()]);

    settings.toggle_favorite(&p2);
    assert_eq!(paths(&settings), vec![p2.clone(), p3.clone(), p1.clone()]);

    settings.toggle_favorite(&p3);
    assert_eq!(paths(&settings), vec![p2, p1, p3]);
}
