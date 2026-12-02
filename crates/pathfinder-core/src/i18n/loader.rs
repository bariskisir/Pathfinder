use crate::platform;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Abstraction for loading locale string tables (Dependency Inversion Principle).
pub trait LocaleSource {
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>>;
    fn discover_locale_codes(&self) -> Vec<String>;
    fn locale_directory(&self) -> Option<PathBuf>;
}

/// Discovers and loads `locales/<code-name>.json` files from disk at startup.
#[derive(Debug, Clone)]
pub struct FilesystemLocaleSource {
    search_dirs: Vec<PathBuf>,
}

impl FilesystemLocaleSource {
    pub fn from_dir(dir: PathBuf) -> Self {
        Self {
            search_dirs: vec![dir],
        }
    }

    /// Builds the standard cross-platform search path list for `locales/`:
    /// 1. `PATHFINDER_LOCALES_DIR` environment override (if set)
    /// 2. `<executable_dir>/locales` (packaged Windows/Linux/macOS release bundles)
    /// 3. `<executable_dir>/../Resources/locales` (macOS `.app` bundle)
    /// 4. `<executable_dir>/../share/pathfinder/locales` (Linux system installs)
    /// 5. `<cwd>/locales` (running from workspace root)
    /// 6. `<config_dir>/locales` (user custom override directory)
    /// 7. Compile-time workspace fallback `<CARGO_MANIFEST_DIR>/../../locales`
    pub fn discover() -> Self {
        let mut dirs = Vec::new();

        if let Ok(env_dir) = std::env::var("PATHFINDER_LOCALES_DIR")
            && !env_dir.trim().is_empty()
        {
            dirs.push(PathBuf::from(env_dir));
        }

        if let Ok(exe) = std::env::current_exe()
            && let Some(exe_dir) = exe.parent()
        {
            dirs.push(exe_dir.join("locales"));
            dirs.push(exe_dir.join("..").join("Resources").join("locales"));
            dirs.push(
                exe_dir
                    .join("..")
                    .join("share")
                    .join("pathfinder")
                    .join("locales"),
            );
        }

        if let Ok(cwd) = std::env::current_dir() {
            dirs.push(cwd.join("locales"));
        }

        dirs.push(platform::config_dir().join("locales"));

        let manifest_locales = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("locales");
        dirs.push(manifest_locales);

        Self { search_dirs: dirs }
    }

    fn resolve_active_dir(&self) -> Option<PathBuf> {
        self.search_dirs
            .iter()
            .find(|d| d.is_dir() && d.join("en.json").is_file())
            .cloned()
    }
}

impl LocaleSource for FilesystemLocaleSource {
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>> {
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
        None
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
                    path.file_stem()
                        .and_then(|s| s.to_str())
                        .map(ToString::to_string)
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
