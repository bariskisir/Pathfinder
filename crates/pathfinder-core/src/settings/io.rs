//! Settings file persistence with atomic temp-file replacement and `serde_ignored`
//! unknown-key diagnostics.

use super::AppSettings;
use super::LayoutRatios;
use super::PaneVisibility;
use super::RepoBookmark;
use super::RepoGroup;
use super::TableColumnWidths;
use crate::platform;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

impl AppSettings {
    /// Returns the platform-specific default path for `settings.json`.
    pub fn default_file_path() -> PathBuf {
        platform::config_dir().join("settings.json")
    }

    /// Loads settings from [`Self::default_file_path`], falling back to defaults on error.
    pub fn load_default() -> Self {
        Self::load_from_path(&Self::default_file_path())
    }

    /// Loads settings from `path`, logging any unknown keys via `tracing::warn!` and
    /// gracefully falling back to `Default` if the file does not exist or contains invalid JSON.
    pub fn load_from_path(path: &Path) -> Self {
        let (settings, unknown_keys) = Self::load_from_path_with_warnings(path);
        for key in &unknown_keys {
            tracing::warn!(unknown_key = %key, "ignoring unknown settings key");
        }
        settings
    }

    /// Loads settings from `path` using `serde_ignored` to report any unrecognized keys.
    #[tracing::instrument(name = "settings.load", level = "debug", skip_all)]
    pub fn load_from_path_with_warnings(path: &Path) -> (Self, Vec<String>) {
        let Ok(content) = fs::read_to_string(path) else {
            return (Self::default(), Vec::new());
        };
        let mut unknown = Vec::new();
        let mut deserializer = serde_json::Deserializer::from_str(&content);
        let parsed: Result<Self, _> = serde_ignored::deserialize(&mut deserializer, |ignored| {
            unknown.push(ignored.to_string());
        });
        match parsed {
            Ok(settings) => (settings, unknown),
            Err(err) => {
                tracing::warn!(error = %err, "failed to parse settings file; falling back to defaults");
                (Self::default(), Vec::new())
            }
        }
    }

    /// Atomically persists settings via a unique sibling temp file + rename so crashes
    /// never corrupt `settings.json` and predictable temp paths are avoided.
    #[tracing::instrument(name = "settings.save", level = "debug", skip_all)]
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let mut tmp = tempfile::Builder::new()
            .prefix(".settings-")
            .suffix(".tmp")
            .tempfile_in(parent)?;
        tmp.write_all(json.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(path).map_err(|err| err.error)?;
        Ok(())
    }

    /// Registers a repository bookmark preserving insertion order (newest added at the bottom).
    /// Re-registering an already known repository keeps its exact position without modifying
    /// `open_tabs`.
    pub fn register_repo(&mut self, path: PathBuf) {
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());

        if let Some(existing) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            if existing.name.trim().is_empty() {
                existing.name = name;
            }
        } else {
            self.recent_repos.push(RepoBookmark {
                name,
                path,
                group: Some("Repositories".to_string()),
                favorite: false,
            });
            while self.recent_repos.len() > 50 {
                if let Some(idx) = self.recent_repos.iter().position(|r| !r.favorite) {
                    self.recent_repos.remove(idx);
                } else {
                    self.recent_repos.remove(0);
                }
            }
        }
    }

    /// Bookmarks `path` (if not yet registered) and records it as the sole active open
    /// repository so startup only reopens the last selected repository.
    pub fn set_active_open_repo(&mut self, path: PathBuf) {
        self.register_repo(path.clone());
        self.open_tabs = vec![path];
    }

    /// Returns repositories sorted with starred (`favorite == true`) first in insertion order,
    /// followed by non-starred repositories in insertion order (newest added at the bottom).
    pub fn ordered_repos(&self) -> Vec<RepoBookmark> {
        let mut out = Vec::with_capacity(self.recent_repos.len());
        out.extend(self.recent_repos.iter().filter(|r| r.favorite).cloned());
        out.extend(self.recent_repos.iter().filter(|r| !r.favorite).cloned());
        out
    }

    /// Toggles the favorite flag for `path` and returns the new state.
    pub fn toggle_favorite(&mut self, path: &Path) -> bool {
        if let Some(entry) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            entry.favorite = !entry.favorite;
            return entry.favorite;
        }
        false
    }

    /// Removes `path` from bookmarks and open tabs.
    pub fn remove_repo(&mut self, path: &Path) {
        self.recent_repos.retain(|r| r.path != path);
        self.open_tabs.retain(|p| p != path);
    }

    /// Renames the display name of the bookmarked repository at `path`.
    pub fn rename_repo(&mut self, path: &Path, new_name: &str) -> bool {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return false;
        }
        if let Some(entry) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            entry.name = trimmed.to_string();
            return true;
        }
        false
    }

    /// Adds a named repository group if non-empty and not already present.
    pub fn add_repo_group(&mut self, name: impl Into<String>) {
        let name = name.into().trim().to_string();
        if !name.is_empty() && !self.repo_groups.iter().any(|g| g.name == name) {
            self.repo_groups.push(RepoGroup {
                name,
                expanded: true,
            });
        }
    }

    /// Removes a non-default repository group and reassigns its members to `Repositories`.
    pub fn remove_repo_group(&mut self, name: &str) {
        if name == "Repositories" {
            return;
        }
        self.repo_groups.retain(|g| g.name != name);
        for repo in &mut self.recent_repos {
            if repo.group.as_deref() == Some(name) {
                repo.group = Some("Repositories".to_string());
            }
        }
    }

    /// Toggles the expanded/collapsed state of a repository group.
    pub fn toggle_repo_group(&mut self, name: &str) {
        if let Some(g) = self.repo_groups.iter_mut().find(|g| g.name == name) {
            g.expanded = !g.expanded;
        }
    }

    /// Assigns `path` to `group`, creating the group when missing.
    pub fn assign_repo_group(&mut self, path: &Path, group: &str) {
        self.add_repo_group(group);
        if let Some(repo) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            repo.group = Some(group.to_string());
        }
    }

    /// Moves a repository bookmark into `group` (creating the group if needed).
    pub fn set_repo_group(&mut self, path: &Path, group: &str) {
        self.assign_repo_group(path, group);
    }

    /// Reorders `from_path` to appear at `to_path`'s position in `recent_repos`
    /// and adopts `to_path`'s group if they differ.
    pub fn reorder_repo(&mut self, from_path: &Path, to_path: &Path) -> bool {
        if from_path == to_path {
            return false;
        }
        let Some(from_idx) = self.recent_repos.iter().position(|r| r.path == from_path) else {
            return false;
        };
        let Some(to_idx) = self.recent_repos.iter().position(|r| r.path == to_path) else {
            return false;
        };
        let target_group = self.recent_repos[to_idx].group.clone();
        let mut entry = self.recent_repos.remove(from_idx);
        entry.group = target_group;
        let insert_idx = if from_idx < to_idx {
            to_idx
        } else {
            to_idx.min(self.recent_repos.len())
        };
        self.recent_repos.insert(insert_idx, entry);
        true
    }

    /// Prepends a commit message to bounded recent history (max 25 entries).
    pub fn record_commit_message(&mut self, message: &str) {
        let trimmed = message.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_commit_messages.retain(|m| m != trimmed);
        self.recent_commit_messages.insert(0, trimmed.to_string());
        if self.recent_commit_messages.len() > 25 {
            self.recent_commit_messages.truncate(25);
        }
    }

    /// Restores default pane visibility, split ratios, and table column widths.
    pub fn reset_layout(&mut self) {
        self.pane_visibility = PaneVisibility::default();
        self.layout_ratios = LayoutRatios::default();
        self.column_widths = TableColumnWidths::default();
    }
}
