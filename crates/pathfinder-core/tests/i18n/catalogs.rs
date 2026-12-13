use pathfinder_core::Catalog;
use pathfinder_core::FilesystemLocaleSource;
use pathfinder_core::LocaleInfo;
use pathfinder_core::LocaleSource;
use pretty_assertions::assert_eq;
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::common::workspace_locales_dir;

#[test]
fn every_builtin_locale_loads_with_identity_and_native_display_name() {
    let locales_dir = workspace_locales_dir();
    let source = FilesystemLocaleSource::from_dir(locales_dir.clone());

    for locale in LocaleInfo::builtin_list() {
        let catalog = Catalog::load_with_source(&locale.code, &source);

        assert_eq!(catalog.active_code(), locale.code.as_str());
        assert_eq!(catalog.active_display_name(), locale.native_name);
        assert_eq!(catalog.locale_directory(), Some(&locales_dir));
        assert_eq!(catalog.t("app.name"), "Pathfinder");
        assert!(
            catalog
                .available_locales()
                .iter()
                .any(|available| available.code == locale.code),
            "{} must be listed as available",
            locale.code
        );
    }
}

#[test]
fn unknown_locale_keeps_requested_code_but_falls_back_to_english() {
    let source = FilesystemLocaleSource::from_dir(workspace_locales_dir());

    let catalog = Catalog::load_with_source("pt-BR", &source);

    assert_eq!(catalog.active_code(), "pt-BR");
    assert_eq!(catalog.t("menu.repository"), "Repository");
}

#[test]
fn locale_codes_normalize_common_aliases() {
    let source = FilesystemLocaleSource::from_dir(workspace_locales_dir());

    for (requested, expected) in [
        ("en-US", "en"),
        ("tr-TR", "tr"),
        ("DE-de", "de"),
        ("fr", "fr"),
        ("zh_cn", "zh-CN"),
        ("zh-hans", "zh-CN"),
        ("ja-JP", "ja"),
        ("es-ES", "es"),
        ("  tr  ", "tr"),
    ] {
        let catalog = Catalog::load_with_source(requested, &source);
        assert_eq!(
            catalog.active_code(),
            expected,
            "requested locale `{requested}`"
        );
    }

    assert_eq!(Catalog::load_with_source("", &source).active_code(), "en");
}

#[test]
fn missing_english_catalog_uses_embedded_fallback() {
    struct EmptyLocaleSource;

    impl LocaleSource for EmptyLocaleSource {
        fn load_strings(&self, _locale_code: &str) -> Option<BTreeMap<String, String>> {
            None
        }

        fn discover_locale_codes(&self) -> Vec<String> {
            Vec::new()
        }

        fn locale_directory(&self) -> Option<PathBuf> {
            None
        }
    }

    let catalog = Catalog::load_with_source("tr", &EmptyLocaleSource);

    assert_eq!(catalog.active_code(), "tr");
    assert_eq!(catalog.t("menu.repository"), "Repository");
    assert_eq!(catalog.t("missing.key"), "missing.key");
    assert!(catalog.locale_directory().is_none());
    assert!(
        catalog
            .available_locales()
            .iter()
            .any(|locale| locale.code == "en")
    );
}
