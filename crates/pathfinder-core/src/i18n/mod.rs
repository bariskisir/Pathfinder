mod loader;
mod locale;

#[cfg(test)]
mod audit_tests;
#[cfg(test)]
mod catalog_tests;

pub use loader::{FilesystemLocaleSource, LocaleSource};
pub use locale::{DEFAULT_LOCALE, LocaleInfo};

use locale::normalize_locale_code;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Immutable lookup catalog loaded from external `locales/*.json` files at startup,
/// with automatic English fallback so missing keys never break the UI.
#[derive(Debug, Clone)]
pub struct Catalog {
    active_code: String,
    active_dir: Option<PathBuf>,
    fallback: BTreeMap<String, String>,
    entries: BTreeMap<String, String>,
    available: Vec<LocaleInfo>,
}

impl Catalog {
    /// Loads a locale using the default filesystem discovery strategy (`locales/`).
    pub fn load_default(requested_code: &str) -> Self {
        let source = FilesystemLocaleSource::discover();
        Self::load_with_source(requested_code, &source)
    }

    /// Dependency-inverted loader accepting any `LocaleSource` implementation.
    pub fn load_with_source(requested_code: &str, source: &dyn LocaleSource) -> Self {
        let code = normalize_locale_code(requested_code);
        let fallback = source
            .load_strings(DEFAULT_LOCALE)
            .unwrap_or_else(embedded_en_fallback);

        let entries = if code == DEFAULT_LOCALE {
            fallback.clone()
        } else {
            source
                .load_strings(&code)
                .unwrap_or_else(|| fallback.clone())
        };

        let mut available = LocaleInfo::builtin_list();
        for discovered in source.discover_locale_codes() {
            if !available.iter().any(|l| l.code == discovered) {
                available.push(LocaleInfo {
                    native_name: discovered.clone(),
                    english_name: discovered.clone(),
                    code: discovered,
                });
            }
        }

        Self {
            active_code: code,
            active_dir: source.locale_directory(),
            fallback,
            entries,
            available,
        }
    }

    pub fn active_code(&self) -> &str {
        &self.active_code
    }

    pub fn locale_directory(&self) -> Option<&PathBuf> {
        self.active_dir.as_ref()
    }

    pub fn available_locales(&self) -> &[LocaleInfo] {
        &self.available
    }

    /// Translates `key` into the active language, falling back to English and finally `key`.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.entries
            .get(key)
            .or_else(|| self.fallback.get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Translates `key` and replaces `{placeholder}` tokens cleanly.
    pub fn t_fmt(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_string();
        for (name, value) in args {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }

    /// Shorthand alias for [`Self::t_fmt`].
    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        self.t_fmt(key, args)
    }

    pub fn active_display_name(&self) -> String {
        self.available
            .iter()
            .find(|l| l.code == self.active_code)
            .map(|l| l.native_name.clone())
            .unwrap_or_else(|| self.active_code.clone())
    }
}

fn embedded_en_fallback() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!("../../../../locales/en.json")).unwrap_or_default()
}
