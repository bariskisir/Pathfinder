use pathfinder_core::Catalog;
use pathfinder_core::FilesystemLocaleSource;
use pathfinder_core::LocaleInfo;
use pathfinder_core::LocaleSource;
use pretty_assertions::assert_eq;
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::common::workspace_locales_dir;

struct StaticLocaleSource {
    entries: BTreeMap<String, String>,
}

impl LocaleSource for StaticLocaleSource {
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>> {
        if locale_code == "en" {
            Some(self.entries.clone())
        } else {
            None
        }
    }

    fn discover_locale_codes(&self) -> Vec<String> {
        vec!["en".to_string()]
    }

    fn locale_directory(&self) -> Option<PathBuf> {
        None
    }
}

#[test]
fn t_fmt_replaces_repeated_placeholders_across_all_locales() {
    let source = FilesystemLocaleSource::from_dir(workspace_locales_dir());

    for locale in LocaleInfo::builtin_list() {
        let catalog = Catalog::load_with_source(&locale.code, &source);
        let rendered = catalog.t_fmt(
            "app.welcome_title",
            &[("name", "Pathfinder"), ("version", "0.9.0")],
        );

        assert!(
            rendered.contains("Pathfinder"),
            "{} rendered `{rendered}`",
            locale.code
        );
        assert!(
            rendered.contains("0.9.0"),
            "{} rendered `{rendered}`",
            locale.code
        );
        assert!(!rendered.contains("{name}"), "{}", locale.code);
        assert!(!rendered.contains("{version}"), "{}", locale.code);
    }
}

#[test]
fn t_fmt_replaces_every_occurrence_of_a_placeholder() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "greeting".to_string(),
        "Hello {name}, goodbye {name}".to_string(),
    );
    let source = StaticLocaleSource { entries };

    let catalog = Catalog::load_with_source("en", &source);

    assert_eq!(
        catalog.t_fmt("greeting", &[("name", "Ada")]),
        "Hello Ada, goodbye Ada"
    );
}

#[test]
fn tf_is_an_alias_and_unknown_keys_are_returned_verbatim() {
    let source = FilesystemLocaleSource::from_dir(workspace_locales_dir());
    let catalog = Catalog::load_with_source("en", &source);
    let args = [("name", "Pathfinder"), ("version", "1.2.3")];

    assert_eq!(
        catalog.tf("app.welcome_title", &args),
        catalog.t_fmt("app.welcome_title", &args)
    );
    assert_eq!(catalog.t_fmt("missing.key", &args), "missing.key");
    assert_eq!(catalog.t("missing.key"), "missing.key");
}
