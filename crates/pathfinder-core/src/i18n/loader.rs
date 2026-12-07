use crate::platform;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Abstraction for discovering and loading localization catalogs from disk or memory.
///
/// # Contract
/// - Implementations must be side-effect free and deterministic for a given `locale_code`.
/// - `load_strings` returns `None` when the requested catalog does not exist or fails to parse
///   rather than panicking, allowing [`Catalog`](crate::Catalog) to fall back to English.
/// - `discover_locale_codes` returns normalized BCP-47-like catalog stems (e.g. `"en"`, `"tr"`).
pub trait LocaleSource {
    /// Loads the key-to-string table for `locale_code`, or `None` if unavailable.
    fn load_strings(&self, locale_code: &str) -> Option<BTreeMap<String, String>>;
    /// Lists all locale codes discovered by this source.
    fn discover_locale_codes(&self) -> Vec<String>;
    /// Returns the backing directory path if catalogs are loaded from the filesystem.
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

    /// Builds the ordered locale search path list for Windows, macOS `.app`, Linux `.deb`,
    /// Linux AppImage (`$APPDIR`), portable archives, and development runs.
    pub fn build_search_dirs(
        env_override: Option<PathBuf>,
        appdir: Option<PathBuf>,
        exe_path: Option<PathBuf>,
        cwd: Option<PathBuf>,
        config_dir: PathBuf,
    ) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(env_dir) = env_override {
            dirs.push(env_dir);
        }
        if let Some(app_root) = appdir {
            dirs.push(
                app_root
                    .join("usr")
                    .join("share")
                    .join("pathfinder")
                    .join("locales"),
            );
        }
        if let Some(exe) = exe_path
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
        #[cfg(target_os = "linux")]
        {
            dirs.push(PathBuf::from("/usr/share/pathfinder/locales"));
            dirs.push(PathBuf::from("/usr/local/share/pathfinder/locales"));
        }
        if let Some(cur) = cwd {
            dirs.push(cur.join("locales"));
        }
        dirs.push(config_dir.join("locales"));
        dirs.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("locales"),
        );
        dirs
    }

    pub fn discover() -> Self {
        let env_override = std::env::var("PATHFINDER_LOCALES_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        let appdir = std::env::var("APPDIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        let search_dirs = Self::build_search_dirs(
            env_override,
            appdir,
            std::env::current_exe().ok(),
            std::env::current_dir().ok(),
            platform::config_dir(),
        );
        Self { search_dirs }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_dirs_cover_macos_app_bundle_and_linux_install_layouts() {
        let mac_dirs = FilesystemLocaleSource::build_search_dirs(
            None,
            None,
            Some(PathBuf::from(
                "/Applications/Pathfinder.app/Contents/MacOS/pathfinder",
            )),
            None,
            PathBuf::from("/tmp/cfg"),
        );
        assert!(mac_dirs.contains(&PathBuf::from(
            "/Applications/Pathfinder.app/Contents/MacOS/../Resources/locales"
        )));

        let linux_dirs = FilesystemLocaleSource::build_search_dirs(
            None,
            Some(PathBuf::from("/tmp/mount_appdir")),
            Some(PathBuf::from("/usr/bin/pathfinder")),
            None,
            PathBuf::from("/tmp/cfg"),
        );
        assert!(linux_dirs.contains(&PathBuf::from(
            "/tmp/mount_appdir/usr/share/pathfinder/locales"
        )));
        assert!(linux_dirs.contains(&PathBuf::from("/usr/bin/../share/pathfinder/locales")));
    }
}
