use crate::foundation::platform;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub trait LocaleSource {
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>>;

    fn discover_locale_codes(&self) -> Vec<String>;

    fn locale_directory(&self) -> Option<PathBuf>;
}

#[derive(Debug, Clone)]
pub struct FilesystemLocaleSource {
    search_dirs: Vec<PathBuf>,
    bundled: bool,
}

impl FilesystemLocaleSource {
    pub fn from_dir(dir: PathBuf) -> Self {
        Self { search_dirs: vec![dir], bundled: false }
    }

    pub fn build_search_dirs(
        env_override: Option<PathBuf>,
        appdir: Option<PathBuf>,
        exe_path: Option<PathBuf>,
        config_dir: PathBuf,
    ) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(env_dir) = env_override {
            dirs.push(env_dir);
        }
        if let Some(app_root) = appdir {
            dirs.push(app_root.join("usr").join("share").join("pathfinder").join("locales"));
        }
        if let Some(exe) = exe_path
            && let Some(exe_dir) = exe.parent()
        {
            dirs.push(exe_dir.join("locales"));
            dirs.push(exe_dir.join("..").join("Resources").join("locales"));
            dirs.push(exe_dir.join("..").join("share").join("pathfinder").join("locales"));
        }
        #[cfg(target_os = "linux")]
        {
            dirs.push(PathBuf::from("/usr/share/pathfinder/locales"));
            dirs.push(PathBuf::from("/usr/local/share/pathfinder/locales"));
        }
        dirs.push(config_dir.join("locales"));
        dirs.retain(|dir| dir.is_absolute());
        dirs
    }

    pub fn discover() -> Self {
        let env_override =
            std::env::var("PATHFINDER_LOCALES_DIR").ok().filter(|s| !s.trim().is_empty()).map(PathBuf::from);
        let appdir = std::env::var("APPDIR").ok().filter(|s| !s.trim().is_empty()).map(PathBuf::from);
        let search_dirs =
            Self::build_search_dirs(env_override, appdir, std::env::current_exe().ok(), platform::config_dir());
        Self { search_dirs, bundled: true }
    }

    fn resolve_active_dir(&self) -> Option<PathBuf> {
        self.search_dirs.iter().find(|d| d.is_dir() && d.join("en.json").is_file()).cloned()
    }
}

impl LocaleSource for FilesystemLocaleSource {
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>> {
        if !locale_code.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) {
            return None;
        }
        let filename = format!("{locale_code}.json");
        for dir in &self.search_dirs {
            let candidate = dir.join(&filename);
            if candidate.is_file()
                && let Ok(raw) = fs::read_to_string(&candidate)
                && let Ok(parsed) = serde_json::from_str::<BTreeMap<String, String>>(&raw)
            {
                return Some(parsed);
            }
        }
        if !self.bundled {
            return None;
        }
        let raw = match locale_code {
            "de" => include_str!("../../../locales/de.json"),
            "en" => include_str!("../../../locales/en.json"),
            "es" => include_str!("../../../locales/es.json"),
            "fr" => include_str!("../../../locales/fr.json"),
            "ja" => include_str!("../../../locales/ja.json"),
            "tr" => include_str!("../../../locales/tr.json"),
            "zh-CN" => include_str!("../../../locales/zh-CN.json"),
            _ => return None,
        };
        serde_json::from_str(raw).ok()
    }

    fn discover_locale_codes(&self) -> Vec<String> {
        let Some(dir) = self.resolve_active_dir() else {
            return Vec::new();
        };
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut codes: Vec<String> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    path.file_stem().and_then(|s| s.to_str()).map(ToString::to_string)
                } else {
                    None
                }
            })
            .collect();
        codes.sort();
        codes
    }

    fn locale_directory(&self) -> Option<PathBuf> {
        self.resolve_active_dir()
    }
}

#[cfg(test)]
#[path = "../../../tests/core/i18n/loader.rs"]
mod tests;
