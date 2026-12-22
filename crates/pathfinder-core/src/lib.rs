//! Core configuration, themes, localization, keymaps, syntax highlighting, and OS launchers
//! for **Pathfinder**.
//!
//! This crate has no GPUI or Git CLI dependency; it owns typed settings persistence with JSON
//! schema generation, 7-language i18n catalogs, semantic Dark/Light/System palettes, keyboard
//! shortcut metadata, and cross-platform launcher utilities.

#![deny(clippy::print_stdout, clippy::print_stderr)]

mod error;
pub mod external_tools;
pub mod i18n;
pub mod keymap;
mod metadata;
pub mod platform;
pub mod secret_store;
pub mod settings;
pub mod syntax;
mod text;
pub mod theme;

pub use error::Error;
pub use error::Result;
pub use external_tools::ExternalTool;
pub use external_tools::ToolContext;
pub use external_tools::expand_template;
pub use i18n::Catalog;
pub use i18n::DEFAULT_LOCALE;
pub use i18n::FilesystemLocaleSource;
pub use i18n::LocaleInfo;
pub use i18n::LocaleSource;
pub use keymap::ActionCategory;
pub use keymap::KeyShortcut;
pub use keymap::ShortcutRegistry;
pub use keymap::ShortcutScope;
pub use metadata::APP_NAME;
pub use metadata::APP_VERSION;
pub use metadata::AUTHOR_NAME;
pub use metadata::AUTHOR_URL;
pub use metadata::DEFAULT_REPO_NAME;
pub use metadata::DEFAULT_REPO_OWNER;
pub use metadata::ISSUES_URL;
pub use metadata::RELEASES_URL;
pub use metadata::REPO_URL;
pub use platform::PlatformKind;
pub use platform::config_dir;
pub use platform::current_platform;
pub use platform::open_file_default;
pub use platform::open_in_editor;
pub use platform::open_in_git_bash;
pub use platform::open_in_powershell;
pub use platform::open_in_vscode;
pub use platform::open_url;
pub use platform::primary_modifier_label;
pub use platform::reveal_in_file_manager;
pub use secret_store::{delete_secret, load_secret, store_secret};
pub use settings::AppSettings;
pub use settings::ChangesScope;
pub use settings::CommitCommentMode;
pub use settings::DefaultPullMode;
pub use settings::DiffToolRule;
pub use settings::DiffViewMode;
pub use settings::EditorBehaviorSettings;
pub use settings::FileFilterSettings;
pub use settings::FilenameMatchMode;
pub use settings::JournalViewSettings;
pub use settings::LOW_LEVEL_PROPERTIES;
pub use settings::LayoutRatios;
pub use settings::LowLevelPropertySpec;
pub use settings::LowLevelValueKind;
pub use settings::PaneVisibility;
pub use settings::Perspective;
pub use settings::ProxyMode;
pub use settings::ProxySettings;
pub use settings::RepoBookmark;
pub use settings::RepoGroup;
pub use settings::ReviewProviderConfig;
pub use settings::SETTINGS_SCHEMA_VERSION;
pub use settings::SyncOrder;
pub use settings::TableColumnWidths;
pub use settings::ToolbarButtonsVisibility;
pub use settings::ToolbarGroupsVisibility;
pub use settings::UpdateSettings;
pub use settings::WindowBoundsState;
pub use settings::WorkingTreeJournalPosition;
pub use syntax::SyntaxTokenKind;
pub use syntax::highlight_line;
pub use syntax::is_image_path;
pub use text::truncate_chars;
pub use theme::ColorRgba;
pub use theme::PathFinderPalette;
pub use theme::ResolvedThemeMode;
pub use theme::ThemePreference;
pub use theme::UiFontFamily;
pub use theme::detect_system_dark_mode;
pub use theme::resolve_theme_mode;
