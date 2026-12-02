use super::color::ColorRgba;
use super::dark::dark_palette;
use super::light::light_palette;
use super::{ResolvedThemeMode, ThemePreference, resolve_theme_mode};

/// Complete desktop color palette (`Dark` & `Light`) tuned for high-density
/// Git repository inspection, diffs, and multi-lane commit graphs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathFinderPalette {
    pub mode: ResolvedThemeMode,
    pub name: &'static str,

    // Workbench & Chrome
    pub title_bar_bg: ColorRgba,
    pub title_bar_fg: ColorRgba,
    pub sidebar_bg: ColorRgba,
    pub sidebar_fg: ColorRgba,
    pub panel_bg: ColorRgba,
    pub editor_bg: ColorRgba,
    pub editor_fg: ColorRgba,
    pub widget_bg: ColorRgba,
    pub quick_input_bg: ColorRgba,
    pub menu_bg: ColorRgba,
    pub tab_active_bg: ColorRgba,
    pub tab_active_fg: ColorRgba,
    pub tab_inactive_bg: ColorRgba,
    pub tab_inactive_fg: ColorRgba,

    // Inputs & Controls
    pub input_bg: ColorRgba,
    pub input_fg: ColorRgba,
    pub input_border: ColorRgba,
    pub input_placeholder: ColorRgba,
    pub border: ColorRgba,

    // Primary Blue Accents & Focus
    pub accent_blue: ColorRgba,
    pub accent_blue_hover: ColorRgba,
    pub accent_blue_fg: ColorRgba,
    pub focus_border: ColorRgba,
    pub link_fg: ColorRgba,
    pub badge_bg: ColorRgba,
    pub badge_fg: ColorRgba,

    // Status Bar
    pub status_bar_bg: ColorRgba,
    pub status_bar_fg: ColorRgba,
    pub status_bar_border: ColorRgba,
    pub status_bar_accent_bg: ColorRgba,
    pub status_bar_accent_fg: ColorRgba,
    pub status_bar_warning_bg: ColorRgba,
    pub status_bar_warning_fg: ColorRgba,

    // Lists, Trees, Tables & Selections
    pub list_active_selection_bg: ColorRgba,
    pub list_active_selection_fg: ColorRgba,
    pub list_inactive_selection_bg: ColorRgba,
    pub list_hover_bg: ColorRgba,
    pub editor_selection_bg: ColorRgba,
    pub line_number_fg: ColorRgba,
    pub line_number_active_fg: ColorRgba,
    pub muted_fg: ColorRgba,

    // Semantic Status
    pub error_fg: ColorRgba,
    pub warning_fg: ColorRgba,
    pub info_fg: ColorRgba,

    // Git Decorations
    pub git_added: ColorRgba,
    pub git_modified: ColorRgba,
    pub git_deleted: ColorRgba,
    pub git_renamed: ColorRgba,
    pub git_untracked: ColorRgba,
    pub git_ignored: ColorRgba,
    pub git_conflict: ColorRgba,
    pub git_submodule: ColorRgba,

    // Gutter & Diff Viewer
    pub gutter_added: ColorRgba,
    pub gutter_modified: ColorRgba,
    pub gutter_deleted: ColorRgba,
    pub diff_inserted_line_bg: ColorRgba,
    pub diff_inserted_word_bg: ColorRgba,
    pub diff_removed_line_bg: ColorRgba,
    pub diff_removed_word_bg: ColorRgba,
    pub diff_hunk_bg: ColorRgba,
    pub diff_hunk_fg: ColorRgba,

    // 3-Way Merge Conflict Solver
    pub merge_current_header_bg: ColorRgba,
    pub merge_current_content_bg: ColorRgba,
    pub merge_incoming_header_bg: ColorRgba,
    pub merge_incoming_content_bg: ColorRgba,
    pub merge_base_header_bg: ColorRgba,
    pub merge_base_content_bg: ColorRgba,

    // Commit Graph
    pub graph_ref_local: ColorRgba,
    pub graph_ref_remote: ColorRgba,
    pub graph_ref_base: ColorRgba,
    pub graph_lanes: [ColorRgba; 16],
}

impl PathFinderPalette {
    pub fn for_mode(mode: ResolvedThemeMode) -> Self {
        match mode {
            ResolvedThemeMode::Dark => Self::dark(),
            ResolvedThemeMode::Light => Self::light(),
        }
    }

    pub fn for_preference(pref: ThemePreference, system_is_dark: bool) -> Self {
        Self::for_mode(resolve_theme_mode(pref, system_is_dark))
    }

    /// Slate-neutral Dark theme designed for crisp, low-fatigue Git desktop workflows.
    pub fn dark() -> Self {
        dark_palette()
    }

    /// Clean neutral Light theme tuned for sharp readability across dense tables and diffs.
    pub fn light() -> Self {
        light_palette()
    }
}
