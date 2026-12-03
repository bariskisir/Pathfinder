use super::{AppSettings, LayoutRatios, PaneVisibility, RepoBookmark, RepoGroup};
use crate::platform;
use std::fs;
use std::path::{Path, PathBuf};

impl AppSettings {
    pub fn default_file_path() -> PathBuf {
        platform::config_dir().join("settings.json")
    }

    pub fn load_default() -> Self {
        Self::load_from_path(&Self::default_file_path())
    }

    /// Loads settings from `path`, gracefully falling back to `Default` if the
    /// file does not exist or contains invalid JSON.
    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save_default(&self) -> std::io::Result<()> {
        self.save_to_path(&Self::default_file_path())
    }

    /// Atomically persists settings via temp file + rename so crashes never corrupt settings.
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Registers a repository preserving insertion order (newest added at the bottom).
    /// Re-opening an already registered repository keeps its exact position.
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
                path: path.clone(),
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

        if !self.open_tabs.contains(&path) {
            self.open_tabs.push(path);
        }
    }

    /// Returns repositories sorted with starred (`favorite == true`) first in insertion order,
    /// followed by non-starred repositories in insertion order (newest added at the bottom).
    pub fn ordered_repos(&self) -> Vec<RepoBookmark> {
        let mut out = Vec::with_capacity(self.recent_repos.len());
        out.extend(self.recent_repos.iter().filter(|r| r.favorite).cloned());
        out.extend(self.recent_repos.iter().filter(|r| !r.favorite).cloned());
        out
    }

    pub fn toggle_favorite(&mut self, path: &Path) -> bool {
        if let Some(entry) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            entry.favorite = !entry.favorite;
            return entry.favorite;
        }
        false
    }

    pub fn remove_repo(&mut self, path: &Path) {
        self.recent_repos.retain(|r| r.path != path);
        self.open_tabs.retain(|p| p != path);
    }

    pub fn add_repo_group(&mut self, name: impl Into<String>) {
        let name = name.into().trim().to_string();
        if !name.is_empty() && !self.repo_groups.iter().any(|g| g.name == name) {
            self.repo_groups.push(RepoGroup {
                name,
                expanded: true,
            });
        }
    }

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

    pub fn toggle_repo_group(&mut self, name: &str) {
        if let Some(g) = self.repo_groups.iter_mut().find(|g| g.name == name) {
            g.expanded = !g.expanded;
        }
    }

    pub fn assign_repo_group(&mut self, path: &Path, group: &str) {
        self.add_repo_group(group);
        if let Some(repo) = self.recent_repos.iter_mut().find(|r| r.path == path) {
            repo.group = Some(group.to_string());
        }
    }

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

    pub fn reset_layout(&mut self) {
        self.pane_visibility = PaneVisibility::default();
        self.layout_ratios = LayoutRatios::default();
    }
}
