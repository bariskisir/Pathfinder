use crate::foundation::Catalog;
use crate::foundation::FilesystemLocaleSource;
use crate::foundation::LocaleSource;
use pretty_assertions::assert_eq;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn filesystem_source_discovers_sorted_codes_and_skips_malformed_catalogs() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("en.json"), r#"{"app.name":"Pathfinder","menu.repository":"Repository"}"#).unwrap();
    fs::write(dir.path().join("tr.json"), r#"{"app.name":"Pathfinder","menu.repository":"Depo"}"#).unwrap();
    fs::write(dir.path().join("broken.json"), "{ not json").unwrap();
    fs::write(dir.path().join("notes.txt"), "ignored").unwrap();

    let source = FilesystemLocaleSource::from_dir(dir.path().to_path_buf());

    assert_eq!(source.discover_locale_codes(), vec!["broken", "en", "tr"]);
    assert!(source.load_strings("broken").is_none());
    assert_eq!(
        source.load_strings("tr").expect("tr catalog").get("menu.repository").map(String::as_str),
        Some("Depo")
    );
    assert_eq!(source.locale_directory(), Some(dir.path().to_path_buf()));
}

#[test]
fn catalog_falls_back_when_requested_locale_file_is_absent() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("en.json"), r#"{"app.name":"Pathfinder","menu.repository":"Repository"}"#).unwrap();
    let source = FilesystemLocaleSource::from_dir(dir.path().to_path_buf());

    let catalog = Catalog::load_with_source("de", &source);

    assert_eq!(catalog.active_code(), "de");
    assert_eq!(catalog.t("menu.repository"), "Repository");
}

#[test]
fn source_without_english_has_no_active_directory() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("tr.json"), "{}").unwrap();
    let source = FilesystemLocaleSource::from_dir(dir.path().to_path_buf());

    assert!(source.locale_directory().is_none());
    assert!(source.discover_locale_codes().is_empty());
}

#[test]
fn search_dirs_put_explicit_overrides_first_and_include_portable_locations() {
    let override_dir = PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/override-locales");
    let appdir = PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/AppDir");
    let exe = PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/app/bin/pathfinder");
    let cwd = PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/work");
    let config = PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/config");

    let dirs = FilesystemLocaleSource::build_search_dirs(
        Some(override_dir.clone()),
        Some(appdir.clone()),
        Some(exe.clone()),
        config.clone(),
    );

    assert_eq!(dirs.first(), Some(&override_dir));
    assert!(dirs.contains(&appdir.join("usr/share/pathfinder/locales")));
    assert!(dirs.contains(&exe.parent().unwrap().join("locales")));
    assert!(!dirs.contains(&cwd.join("locales")));
    assert!(dirs.contains(&config.join("locales")));
}
