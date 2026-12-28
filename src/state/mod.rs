mod app_init;
mod app_init_subs;
mod async_ops;
mod commits;
mod git_actions;
mod integration;
mod interface;
mod keyboard;
mod navigation;
mod repo_tab;
pub(crate) use repo_tab::agents_tree::{AgentWorktreeRow, build_agent_worktree_rows, linked_worktrees};
pub(crate) use repo_tab::diff_cache;
mod repositories;
mod settings_i18n;
mod special_views;
mod telemetry;
pub mod types;
mod updater;
mod windows;

pub use async_ops::{AsyncSuccessCallback, DiffExpandTarget, PendingSshRetry, SshRemoteHint};
pub use integration::{Integration, IntegrationAction, RevisionPicker};
pub use repo_tab::{
    BLAME_FILE_ROW_HEIGHT, BRANCH_ROW_HEIGHT, BranchListRow, BranchSectionKind, DIFF_CODE_LINE_HEIGHT,
    DIFF_HUNK_HEIGHT, DIFF_LINE_HEIGHT, FILE_ROW_HEIGHT, JOURNAL_PAGE_SIZE, JOURNAL_ROW_HEIGHT, LOG_PAGE_INITIAL,
    LOG_PAGE_SIZE, LOG_PAGE_STEP, LOG_ROW_HEIGHT, RepoTabState, WORKFLOW_ROW_HEIGHT, WORKFLOW_WT_ROW_HEIGHT,
};
pub use types::{
    ActiveModal, ActiveSpecialView, BlameHighlightMode, CloneStep, CloneWizardState, ColumnResizeDrag,
    ColumnResizeTarget, ContextMenuState, ContextMenuTarget, DeviceFlowModalState, FileSortColumn,
    FilesStatusFilter, FocusedPane, GitFlowActionKind, GutterHoverActionKind, HoveredGutterBlock,
    InlineCommentDraft, LogRefScope, PrefsTab, RepoSettingsDraft, RepoSettingsTab, ReviewBoardState,
    ReviewBranchPickerKind, ReviewDetailTab, ReviewUiInputs, RightLowerTab, SplitFocusArea, ToastKind,
    ToastMessage, ToolbarDropdown, TopMenu, UpdateUiState, WorkflowNavTab,
};
pub use window_bounds::{registered_main_windows, resolve_saved_window_bounds};
pub(crate) use windows::layout_persist;
use windows::window_bounds;

use crate::foundation::{AppSettings, Catalog, PathFinderPalette, Perspective};
use crate::git::{GitInstallationStatus, SystemGitRunner};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::input::{EditorState, InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::{Entity, FocusHandle, Subscription};
use std::path::PathBuf;
use std::time::Instant;

pub struct PathFinderApp {
    pub ci_meta_expanded: bool,
    pub ci_show_file_paths: bool,
    pub ci_hide_file_list: bool,
    pub active_col_resize: Option<ColumnResizeDrag>,
    pub layout_reset_epoch: u32,
    pub discard_revert_to_head: bool,
    pub discard_checked_paths: std::collections::HashSet<String>,
    pub push_confirm_dont_show: bool,
    pub exit_confirm_dont_show: bool,
    pub(crate) confirmed_exit: bool,
    pub set_upstream_picker_open: bool,
    pub focus_handle: FocusHandle,
    pub modal_focus_handle: FocusHandle,
    pub(crate) last_modal_open: bool,
    pub(crate) file_selection_anchor: Option<(PathBuf, String)>,
    pub(crate) file_selection_cursor: Option<(PathBuf, String)>,
    pub(crate) original_preferences: Option<AppSettings>,
    pub(crate) settings_failure: std::cell::Cell<bool>,
    pub(crate) commit_drafts: std::collections::HashMap<PathBuf, String>,
    pub settings: AppSettings,
    pub settings_path: PathBuf,
    pub catalog: Catalog,
    pub palette: PathFinderPalette,
    pub runner: SystemGitRunner,
    pub git_installation: GitInstallationStatus,
    pub git_version: String,
    pub tabs: Vec<RepoTabState>,
    pub active_tab_idx: usize,
    pub selected_repo_path: Option<PathBuf>,
    pub repo_remote_urls: std::collections::HashMap<PathBuf, Option<String>>,
    pub active_repo_dirs_expanded: bool,
    pub perspective: Perspective,
    pub focused_pane: FocusedPane,
    pub maximized_pane: Option<FocusedPane>,
    pub commit_inspector_focus: SplitFocusArea,
    pub special_view_focus: SplitFocusArea,
    pub open_menu: Option<TopMenu>,
    pub open_toolbar_dropdown: Option<ToolbarDropdown>,
    pub files_status_filter: FilesStatusFilter,
    pub files_view_menu_open: bool,
    pub journal_view_menu_open: bool,
    pub changes_menu_open: bool,
    pub changes_find_open: bool,
    pub(crate) main_window_active: bool,
    changes_search: Option<git_actions::ChangesSearch>,
    pub changes_goto_line_open: bool,
    pub changes_lang_picker_open: bool,
    pub changes_syntax_override: Option<String>,
    pub gf_cfg_mode: crate::git::GitFlowMode,
    pub gf_cfg_remote: String,
    pub gf_action_base: String,
    pub gf_remote_picker_open: bool,
    pub gf_base_picker_open: bool,
    pub open_submenu: Option<String>,
    pub menu_scroll_offset: usize,
    pub diff_hunk_cursor: usize,
    pub context_menu: Option<ContextMenuState>,
    pub context_menu_scroll_offset: usize,
    pub context_menu_submenu: Option<String>,
    pub modal: ActiveModal,
    pub(crate) revision_filter: Entity<InputState>,
    pub(crate) revision_scroll: VirtualListScrollHandle,
    pub(crate) pending_ssh_retry: Option<PendingSshRetry>,
    pub(crate) pending_ssh_return_modal: Option<ActiveModal>,
    pub repo_settings_tab: RepoSettingsTab,
    pub repo_settings_draft: RepoSettingsDraft,
    pub repo_settings_initial: RepoSettingsDraft,
    pub global_config_entries: Vec<crate::git::ConfigEntry>,
    pub global_config_tab: RepoSettingsTab,
    pub global_config_draft: RepoSettingsDraft,
    pub global_config_initial: RepoSettingsDraft,
    pub update_state: UpdateUiState,
    pub toast: Option<ToastMessage>,
    pub last_window_title: String,

    pub active_jobs: usize,
    pub busy_label: Option<String>,
    pub(crate) open_repo_gen: u64,
    pub(crate) refresh_gen: u64,
    pub(crate) compare_gen: u64,
    pub(crate) diff_gen: u64,
    pub(crate) wt_prefetch_gen: u64,
    pub(crate) commit_gen: u64,
    pub(crate) commit_file_gen: u64,
    pub(crate) commit_prefetch_gen: u64,
    pub(crate) stash_gen: u64,
    pub(crate) log_page_gen: u64,
    pub(crate) journal_load_gen: u64,
    pub(crate) refresh_in_flight: bool,
    pub(crate) last_watcher_refresh: Option<Instant>,
    pub(crate) last_bounds_save: Option<Instant>,

    pub file_filter_input: Entity<InputState>,
    pub branch_filter_input: Entity<InputState>,
    pub log_search_input: Entity<InputState>,
    pub blame_file_filter_input: Entity<InputState>,
    pub blame_files_scroll_handle: VirtualListScrollHandle,
    pub blame_lines_scroll_handle: VirtualListScrollHandle,
    pub blame_commit_picker_open: bool,
    pub blame_highlight_mode: BlameHighlightMode,
    pub blame_highlight_commit: Option<String>,
    pub file_compare_scroll_handle: VirtualListScrollHandle,
    pub pending_file_compare_scroll:
        std::rc::Rc<std::cell::Cell<Option<crate::ui::views::split_diff::PendingSplitScroll>>>,
    pub index_editor_scroll_handle: VirtualListScrollHandle,
    pub pending_index_editor_scroll: Option<usize>,
    pub index_editor_scroll_x: f32,
    pub index_editor_line_input: Entity<InputState>,
    pub index_editor_editing_line: Option<usize>,
    pub(crate) syncing_ie_editor: bool,
    pub conflict_solver_scroll_handle: VirtualListScrollHandle,
    pub hovered_gutter_block: Option<HoveredGutterBlock>,
    pub(crate) toolbar_scroll: gpui_kit::ScrollHandle,
    pub prefs_scroll_handle: gpui_kit::ScrollHandle,
    pub prefs_tree_scroll_handle: gpui_kit::ScrollHandle,
    pub error_dialog_scroll_handle: gpui_kit::ScrollHandle,
    pub commit_inspector_files_scroll: VirtualListScrollHandle,
    pub log_commit_files_scroll: VirtualListScrollHandle,
    pub wf_commit_files_scroll: VirtualListScrollHandle,
    pub fh_list_scroll: gpui_kit::ScrollHandle,
    pub cmp_files_scroll: VirtualListScrollHandle,
    pub reflog_scroll: gpui_kit::ScrollHandle,
    pub interactive_rebase_scroll: gpui_kit::ScrollHandle,
    pub grep_scroll: gpui_kit::ScrollHandle,
    pub quick_find_scroll: VirtualListScrollHandle,
    pub quick_find_selected_idx: usize,
    pub repos_scroll: gpui_kit::ScrollHandle,
    pub agents_worktrees_scroll: gpui_kit::ScrollHandle,
    pub last_viewport_width: f32,
    pub conflict_current_idx: usize,
    pub conflict_manual_edit: bool,
    pub(crate) conflict_editor_synced: bool,
    pub conflict_overview_ruler: std::rc::Rc<crate::ui::views::overview_ruler::OverviewRulerModel>,
    pub commit_message_input: Entity<TextareaState>,
    pub modal_input_1: Entity<InputState>,
    pub modal_input_2: Entity<InputState>,
    pub modal_input_3: Entity<InputState>,
    pub pref_git_name_input: Entity<InputState>,
    pub pref_git_email_input: Entity<InputState>,
    pub pref_git_path_input: Entity<InputState>,
    pub prefs_search_input: Entity<InputState>,
    pub prefs_low_level_filter_input: Entity<InputState>,
    pub prefs_low_level_value_input: Entity<InputState>,
    pub prefs_low_level_selected_key: Option<String>,
    pub prefs_shortcuts_filter_input: Entity<InputState>,
    pub prefs_shortcuts_assign_input: Entity<InputState>,
    pub changes_find_input: Entity<InputState>,
    pub changes_goto_line_input: Entity<InputState>,
    pub gf_master_input: Entity<InputState>,
    pub gf_develop_input: Entity<InputState>,
    pub gf_feature_input: Entity<InputState>,
    pub gf_release_input: Entity<InputState>,
    pub gf_hotfix_input: Entity<InputState>,
    pub gf_support_input: Entity<InputState>,
    pub gf_version_tag_input: Entity<InputState>,
    pub prefs_collapsed_groups: std::collections::HashSet<&'static str>,
    pub prefs_editor_tab: u8,
    pub prefs_selected_shortcut_idx: Option<usize>,
    pub code_editor_input: Entity<EditorState>,
    pub file_compare_line_input: Entity<InputState>,
    pub file_compare_editing_line: Option<usize>,
    pub(crate) syncing_fc_editor: bool,
    pub ui_scale_slider: Entity<SliderState>,
    pub review_ui: ReviewUiInputs,
    pub commit_inspector_change_idx: usize,
    pub(crate) return_commit_inspector: Option<(String, usize)>,
    pub(crate) detail_windows: crate::ui::DetailWindowsState,
    pub(crate) watcher_task: Option<gpui_kit::Task<()>>,
    pub(crate) auto_fetch_task: Option<gpui_kit::Task<()>>,
    pub(crate) diff_cache_cleanup_task: Option<gpui_kit::Task<()>>,

    pub(super) _subscriptions: Vec<Subscription>,
}
