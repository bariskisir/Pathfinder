use super::*;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn workspace_locales_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("locales")
}

#[test]
fn all_seven_locale_files_exist_and_have_exact_key_parity_with_english() {
    let dir = workspace_locales_dir();
    let source = FilesystemLocaleSource::from_dir(dir);
    let en = source
        .load_strings("en")
        .expect("en.json must exist and parse");
    assert!(en.len() >= 150, "expected full UI catalog in en.json");
    let en_keys: BTreeSet<&String> = en.keys().collect();

    for locale in LocaleInfo::builtin_list() {
        let map = source
            .load_strings(&locale.code)
            .unwrap_or_else(|| panic!("missing or invalid locale file: {}.json", locale.code));
        let keys: BTreeSet<&String> = map.keys().collect();
        let missing: Vec<_> = en_keys.difference(&keys).collect();
        let extra: Vec<_> = keys.difference(&en_keys).collect();
        assert!(
            missing.is_empty(),
            "locale {} is missing keys: {:?}",
            locale.code,
            missing
        );
        assert!(
            extra.is_empty(),
            "locale {} has unexpected extra keys: {:?}",
            locale.code,
            extra
        );
        for (k, v) in &map {
            assert!(
                !v.trim().is_empty(),
                "locale {} has empty value for key {}",
                locale.code,
                k
            );
        }
    }
}

#[test]
fn catalog_loads_disk_locales_formats_placeholders_and_falls_back() {
    let source = FilesystemLocaleSource::from_dir(workspace_locales_dir());

    let en = Catalog::load_with_source("en", &source);
    assert_eq!(crate::APP_NAME, "Pathfinder");
    assert_eq!(en.active_code(), "en");
    assert_eq!(en.t("app.name"), "Pathfinder");
    assert_eq!(en.t("menu.repository"), "Repository");
    assert_eq!(
        en.t_fmt(
            "app.welcome_title",
            &[("name", crate::APP_NAME), ("version", "0.1.0")]
        ),
        "Welcome to Pathfinder v0.1.0"
    );

    let tr = Catalog::load_with_source("tr", &source);
    assert_eq!(tr.active_code(), "tr");
    assert_eq!(tr.t("menu.repository"), "Depo");
    assert_eq!(tr.t("git_missing.title"), "Sistemde Git Bulunamadı");

    let zh = Catalog::load_with_source("zh-cn", &source);
    assert_eq!(zh.active_code(), "zh-CN");
    assert_eq!(zh.t("menu.repository"), "仓库");

    let ja = Catalog::load_with_source("ja", &source);
    assert_eq!(ja.t("menu.repository"), "リポジトリ");

    // Unknown key returns key itself cleanly.
    assert_eq!(tr.t("nonexistent.key"), "nonexistent.key");

    // `tf` shorthand matches `t_fmt`.
    assert_eq!(
        en.tf(
            "app.welcome_title",
            &[("name", crate::APP_NAME), ("version", "0.2.0")]
        ),
        "Welcome to Pathfinder v0.2.0"
    );
}
