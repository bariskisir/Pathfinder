mod io;
mod layout;
mod low_level;
mod types;

pub use layout::LayoutRatios;
pub use layout::PaneVisibility;
pub use layout::TableColumnWidths;
pub use layout::WindowBoundsState;
pub use low_level::LOW_LEVEL_PROPERTIES;
pub use low_level::LowLevelPropertySpec;
pub use low_level::LowLevelValueKind;
pub use types::ChangesScope;
pub use types::CommitCommentMode;
pub use types::DefaultPullMode;
pub use types::DiffToolRule;
pub use types::DiffViewMode;
pub use types::EditorBehaviorSettings;
pub use types::FileFilterSettings;
pub use types::FilenameMatchMode;
pub use types::JournalViewSettings;
pub use types::Perspective;
pub use types::RepoBookmark;
pub use types::RepoGroup;
pub use types::ReviewProviderConfig;
pub use types::SyncOrder;
pub use types::ToolbarButtonsVisibility;
pub use types::ToolbarGroupsVisibility;
pub use types::UpdateSettings;
pub use types::WorkingTreeJournalPosition;

use crate::foundation::external_tools::ExternalTool;
use crate::foundation::i18n::DEFAULT_LOCALE;
use crate::foundation::theme::ThemePreference;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SavedFileFilter {
    pub pattern: String,
    pub regex: bool,
}

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

fn default_schema_version() -> u32 {
    SETTINGS_SCHEMA_VERSION
}

fn default_true() -> bool {
    true
}

fn default_ui_scale_percent() -> u16 {
    100
}

fn default_date_format() -> String {
    "yyyy-MM-dd".to_string()
}

fn default_time_format() -> String {
    "HH:mm".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Complete user configuration persisted at `<config_dir>/preferences.json`.")]
pub struct AppSettings {
    #[serde(default = "default_schema_version")]
    #[schemars(description = "Persisted configuration schema version.")]
    pub schema_version: u32,
    pub theme: ThemePreference,
    #[serde(default = "default_ui_scale_percent")]
    pub ui_scale_percent: u16,
    pub language: String,
    #[schemars(with = "Option<String>")]
    pub git_executable: Option<PathBuf>,
    pub diff_mode: DiffViewMode,
    #[serde(default = "default_true")]
    pub diff_compact: bool,
    #[serde(default = "default_true")]
    pub diff_word_wrap: bool,
    pub diff_context_lines: u32,
    pub ignore_whitespace: bool,
    #[serde(default)]
    pub diff_ignore_case: bool,
    #[serde(default = "default_true")]
    pub diff_ignore_eol: bool,
    #[serde(default = "default_true")]
    pub diff_detect_moves: bool,
    #[serde(default = "default_true")]
    pub diff_scope_automatic: bool,
    pub show_whitespace_chars: bool,
    pub show_line_numbers: bool,
    pub word_level_diff: bool,
    pub max_diff_lines: usize,
    pub scrollbar_always_visible: bool,
    pub auto_refresh_enabled: bool,
    pub auto_fetch_interval_secs: u64,
    pub default_pull_mode: DefaultPullMode,
    #[serde(default)]
    pub sync_order: SyncOrder,
    pub pull_autostash: bool,
    pub fetch_prune: bool,
    pub fetch_tags: bool,
    #[serde(default)]
    pub allow_force_push: bool,
    pub commit_subject_limit: usize,
    pub confirm_before_discard: bool,
    #[serde(default = "default_true")]
    pub confirm_before_push: bool,
    #[serde(default = "default_true")]
    pub confirm_before_exit: bool,
    pub default_perspective: Perspective,
    #[serde(default)]
    pub working_tree_journal_position: WorkingTreeJournalPosition,
    #[serde(default)]
    pub show_repository_path: bool,
    #[serde(default)]
    pub changes_group_directories: bool,
    #[serde(default)]
    pub changes_scope: ChangesScope,
    #[serde(default)]
    pub diff_show_line_endings: bool,
    #[serde(default)]
    pub journal_view: JournalViewSettings,
    #[serde(default)]
    pub auto_fetch_inactive_repositories: bool,
    #[serde(default)]
    pub allow_modifying_pushed_commits: bool,
    #[serde(default = "default_true")]
    pub confirm_pick_or_revert: bool,
    #[serde(default = "default_true")]
    pub reopen_last_repos: bool,
    #[serde(default = "default_true")]
    pub show_welcome_dialog: bool,
    #[serde(default = "default_date_format")]
    pub date_format: String,
    #[serde(default = "default_time_format")]
    pub time_format: String,
    #[serde(default = "default_true")]
    pub verbose_dates: bool,
    #[serde(default)]
    pub filename_match_mode: FilenameMatchMode,
    #[serde(default)]
    pub commit_line_length_guides: bool,
    #[serde(default = "default_true")]
    pub commit_strip_whitespace: bool,
    #[serde(default)]
    pub commit_comment_mode: CommitCommentMode,
    #[serde(default)]
    pub push_all_tags: bool,
    #[serde(default = "default_true")]
    pub detect_renames: bool,
    #[serde(default = "default_true")]
    pub detect_renames_untracked: bool,
    #[serde(default = "default_true")]
    pub refresh_in_background: bool,
    #[serde(default = "default_true")]
    pub warn_submodule_config: bool,
    #[serde(default)]
    pub compare_with_wt_when_staged: bool,
    #[serde(default = "default_true")]
    pub show_resolve_dialog_external: bool,
    #[serde(default = "default_true")]
    pub show_toolbar: bool,
    #[serde(default)]
    pub toolbar_groups: ToolbarGroupsVisibility,
    #[serde(default)]
    pub toolbar_buttons: ToolbarButtonsVisibility,
    #[serde(default)]
    pub double_click_stages: bool,
    #[serde(default)]
    pub file_filter_regex: bool,
    #[schemars(description = "File name filters saved from the Files pane.")]
    pub saved_file_filters: Vec<SavedFileFilter>,
    #[serde(default)]
    pub log_filter_regex: bool,
    #[serde(default)]
    pub editor_behavior: EditorBehaviorSettings,
    #[serde(default = "DiffToolRule::default_diff_tools")]
    pub diff_tools: Vec<DiffToolRule>,
    #[serde(default = "DiffToolRule::default_conflict_solvers")]
    pub conflict_solvers: Vec<DiffToolRule>,
    #[serde(default)]
    pub custom_shortcuts: BTreeMap<String, String>,
    #[serde(default)]
    pub low_level_properties: BTreeMap<String, String>,
    pub pane_visibility: PaneVisibility,
    pub layout_ratios: LayoutRatios,
    #[serde(default)]
    pub column_widths: TableColumnWidths,
    #[serde(default)]
    pub ci_show_file_paths: bool,
    #[serde(default)]
    pub ci_hide_file_list: bool,
    #[serde(default)]
    pub ci_meta_expanded: bool,
    #[serde(default)]
    pub active_repo_dirs_expanded: bool,
    pub file_filters: FileFilterSettings,
    pub updates: UpdateSettings,

    #[serde(default)]
    #[schemars(description = "Share anonymous startup telemetry with Microsoft Application Insights.")]
    pub telemetry_enabled: bool,
    #[schemars(
        description = "External tools offered in menus; defaults depend on the operating system.",
        transform = strip_platform_specific_default
    )]
    pub external_tools: Vec<ExternalTool>,
    pub window_bounds: Option<WindowBoundsState>,
    #[serde(default)]
    pub inspector_window_bounds: Option<WindowBoundsState>,
    #[serde(default)]
    pub special_view_window_bounds: Option<WindowBoundsState>,
    #[schemars(with = "Vec<String>")]
    pub open_tabs: Vec<PathBuf>,
    pub recent_repos: Vec<RepoBookmark>,
    pub repo_groups: Vec<RepoGroup>,
    pub recent_commit_messages: Vec<String>,
    #[serde(default)]
    #[schemars(description = "Configured pull request review hosts (non-secret metadata only).")]
    pub review_configs: Vec<ReviewProviderConfig>,
}

impl AppSettings {
    pub fn normalized_ui_scale_percent(&self) -> u16 {
        let clamped = self.ui_scale_percent.clamp(75, 300);
        ((clamped + 2) / 5 * 5).clamp(75, 300)
    }

    pub fn ui_scale_factor(&self) -> f32 {
        self.normalized_ui_scale_percent() as f32 / 100.0
    }

    pub fn json_schema_pretty() -> crate::foundation::Result<String> {
        let schema = schemars::schema_for!(AppSettings);
        let sorted = sort_json_value(serde_json::to_value(&schema)?);
        let mut rendered = serde_json::to_string_pretty(&sorted)?;
        rendered.push('\n');
        Ok(rendered)
    }
}

fn strip_platform_specific_default(schema: &mut schemars::Schema) {
    schema.remove("default");
}

fn sort_json_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<(String, serde_json::Value)> =
                map.into_iter().map(|(k, v)| (k, sort_json_value(v))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted = serde_json::Map::with_capacity(entries.len());
            for (k, v) in entries {
                sorted.insert(k, v);
            }
            serde_json::Value::Object(sorted)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sort_json_value).collect())
        }
        other => other,
    }
}

#[path = "defaults.rs"]
mod defaults;
