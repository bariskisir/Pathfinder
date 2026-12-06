mod io;
mod layout;
mod types;

#[cfg(test)]
mod tests;

pub use layout::{LayoutRatios, PaneVisibility, WindowBoundsState};
pub use types::{
    DefaultPullMode, DiffViewMode, FileFilterSettings, Perspective, RepoBookmark, RepoGroup,
    ToolbarGroupsVisibility, UpdateSettings,
};

use crate::external_tools::ExternalTool;
use crate::i18n::DEFAULT_LOCALE;
use crate::theme::ThemePreference;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn default_true() -> bool {
    true
}

fn default_ui_scale_percent() -> u16 {
    100
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: ThemePreference,
    #[serde(default = "default_ui_scale_percent")]
    pub ui_scale_percent: u16,
    pub language: String,
    pub git_executable: Option<PathBuf>,
    pub diff_mode: DiffViewMode,
    #[serde(default = "default_true")]
    pub diff_compact: bool,
    #[serde(default = "default_true")]
    pub diff_word_wrap: bool,
    pub diff_context_lines: u32,
    pub ignore_whitespace: bool,
    pub show_whitespace_chars: bool,
    pub show_line_numbers: bool,
    pub word_level_diff: bool,
    pub max_diff_lines: usize,
    pub ui_font_size: f32,
    pub mono_font_size: f32,
    pub scrollbar_always_visible: bool,
    pub auto_refresh_enabled: bool,
    pub auto_fetch_interval_secs: u64,
    pub default_pull_mode: DefaultPullMode,
    pub pull_autostash: bool,
    pub fetch_prune: bool,
    pub fetch_tags: bool,
    #[serde(default)]
    pub allow_force_push: bool,
    pub commit_subject_limit: usize,
    pub confirm_before_discard: bool,
    pub default_perspective: Perspective,
    #[serde(default = "default_true")]
    pub show_toolbar: bool,
    #[serde(default)]
    pub toolbar_groups: ToolbarGroupsVisibility,
    #[serde(default)]
    pub double_click_stages: bool,
    pub pane_visibility: PaneVisibility,
    pub layout_ratios: LayoutRatios,
    pub file_filters: FileFilterSettings,
    pub updates: UpdateSettings,
    pub external_tools: Vec<ExternalTool>,
    pub window_bounds: Option<WindowBoundsState>,
    #[serde(default)]
    pub inspector_window_bounds: Option<WindowBoundsState>,
    #[serde(default)]
    pub special_view_window_bounds: Option<WindowBoundsState>,
    pub open_tabs: Vec<PathBuf>,
    pub recent_repos: Vec<RepoBookmark>,
    pub repo_groups: Vec<RepoGroup>,
    pub recent_commit_messages: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            ui_scale_percent: 100,
            language: DEFAULT_LOCALE.to_string(),
            git_executable: None,
            diff_mode: DiffViewMode::Split,
            diff_compact: true,
            diff_word_wrap: true,
            diff_context_lines: 3,
            ignore_whitespace: false,
            show_whitespace_chars: false,
            show_line_numbers: true,
            word_level_diff: true,
            max_diff_lines: 4_000,
            ui_font_size: 13.0,
            mono_font_size: 12.5,
            scrollbar_always_visible: true,
            auto_refresh_enabled: true,
            auto_fetch_interval_secs: 0,
            default_pull_mode: DefaultPullMode::Merge,
            pull_autostash: true,
            fetch_prune: true,
            fetch_tags: true,
            allow_force_push: false,
            commit_subject_limit: 72,
            confirm_before_discard: true,
            default_perspective: Perspective::WorkingTree,
            show_toolbar: true,
            toolbar_groups: ToolbarGroupsVisibility::default(),
            double_click_stages: false,
            pane_visibility: PaneVisibility::default(),
            layout_ratios: LayoutRatios::default(),
            file_filters: FileFilterSettings::default(),
            updates: UpdateSettings::default(),
            external_tools: ExternalTool::defaults(),
            window_bounds: None,
            inspector_window_bounds: None,
            special_view_window_bounds: None,
            open_tabs: Vec::new(),
            recent_repos: Vec::new(),
            repo_groups: vec![RepoGroup {
                name: "Repositories".to_string(),
                expanded: true,
            }],
            recent_commit_messages: Vec::new(),
        }
    }
}

impl AppSettings {
    /// Clamps and snaps `ui_scale_percent` to the supported `75%..=300%` range in `5%` increments.
    pub fn normalized_ui_scale_percent(&self) -> u16 {
        let clamped = self.ui_scale_percent.clamp(75, 300);
        ((clamped + 2) / 5 * 5).clamp(75, 300)
    }

    /// Returns the UI scale multiplier (`0.75` ..= `3.0`).
    pub fn ui_scale_factor(&self) -> f32 {
        self.normalized_ui_scale_percent() as f32 / 100.0
    }
}
