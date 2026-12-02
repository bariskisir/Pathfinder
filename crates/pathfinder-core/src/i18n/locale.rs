use serde::{Deserialize, Serialize};

pub const DEFAULT_LOCALE: &str = "en";

/// Built-in supported UI languages. Additional custom locales can also be
/// placed in the `locales/` directory as `<code-name>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocaleInfo {
    pub code: String,
    pub native_name: String,
    pub english_name: String,
}

impl LocaleInfo {
    pub fn builtin_list() -> Vec<LocaleInfo> {
        vec![
            LocaleInfo {
                code: "en".to_string(),
                native_name: "English".to_string(),
                english_name: "English".to_string(),
            },
            LocaleInfo {
                code: "tr".to_string(),
                native_name: "Türkçe".to_string(),
                english_name: "Turkish".to_string(),
            },
            LocaleInfo {
                code: "de".to_string(),
                native_name: "Deutsch".to_string(),
                english_name: "German".to_string(),
            },
            LocaleInfo {
                code: "fr".to_string(),
                native_name: "Français".to_string(),
                english_name: "French".to_string(),
            },
            LocaleInfo {
                code: "zh-CN".to_string(),
                native_name: "简体中文".to_string(),
                english_name: "Chinese (Simplified)".to_string(),
            },
            LocaleInfo {
                code: "ja".to_string(),
                native_name: "日本語".to_string(),
                english_name: "Japanese".to_string(),
            },
            LocaleInfo {
                code: "es".to_string(),
                native_name: "Español".to_string(),
                english_name: "Spanish".to_string(),
            },
        ]
    }
}

pub(super) fn normalize_locale_code(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_LOCALE.to_string();
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "zh" | "zh-cn" | "zh_cn" | "zh-hans" => "zh-CN".to_string(),
        "en" | "en-us" | "en-gb" => "en".to_string(),
        "tr" | "tr-tr" => "tr".to_string(),
        "de" | "de-de" => "de".to_string(),
        "fr" | "fr-fr" => "fr".to_string(),
        "ja" | "ja-jp" => "ja".to_string(),
        "es" | "es-es" => "es".to_string(),
        _ => trimmed.to_string(),
    }
}
