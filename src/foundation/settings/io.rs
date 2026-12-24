use super::AppSettings;
use super::LayoutRatios;
use super::PaneVisibility;
use super::RepoBookmark;
use super::RepoGroup;
use super::TableColumnWidths;
use crate::foundation::platform;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

impl AppSettings {
    pub fn default_file_path() -> PathBuf {
        platform::config_dir().join("preferences.json")
    }

    pub fn load_default() -> Self {
        Self::load_from_path(&Self::default_file_path())
    }

    pub fn load_from_path(path: &Path) -> Self {
        let (settings, unknown_keys) = Self::load_from_path_with_warnings(path);
        for key in &unknown_keys {
            tracing::warn!(unknown_key = %key, "ignoring unknown settings key");
        }
        settings
    }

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
            Ok(mut settings) => {
                const PREVIOUS_DETAILS_HEIGHT: f32 = 210.0;
                if settings.layout_ratios.lg_details_top_px == PREVIOUS_DETAILS_HEIGHT {
                    settings.layout_ratios.lg_details_top_px = LayoutRatios::default().lg_details_top_px;
                }
                (settings, unknown)
            }
            Err(err) => {
                tracing::warn!(error = %err, "failed to parse settings file; falling back to defaults");
                (Self::default(), Vec::new())
            }
        }
    }

    #[tracing::instrument(name = "settings.save", level = "debug", skip_all)]
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let mut tmp = tempfile::Builder::new().prefix(".settings-").suffix(".tmp").tempfile_in(parent)?;
        tmp.write_all(json.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(path).map_err(|err| err.error)?;
        Ok(())
    }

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

    pub fn set_active_open_repo(&mut self, path: PathBuf) {
        self.register_repo(path.clone());
        self.open_tabs = vec![path];
    }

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

    pub fn add_repo_group(&mut self, name: impl Into<String>) {
        let name = name.into().trim().to_string();
        if !name.is_empty() && !self.repo_groups.iter().any(|g| g.name == name) {
            self.repo_groups.push(RepoGroup { name, expanded: true });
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

    pub fn set_repo_group(&mut self, path: &Path, group: &str) {
        self.assign_repo_group(path, group);
    }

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
        let insert_idx = if from_idx < to_idx { to_idx } else { to_idx.min(self.recent_repos.len()) };
        self.recent_repos.insert(insert_idx, entry);
        true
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
        self.column_widths = TableColumnWidths::default();
    }
}
