pub mod external_tools;
pub mod i18n;
pub mod keymap;
pub mod platform;
pub mod settings;
pub mod syntax;
pub mod theme;

pub use external_tools::{ExternalTool, ToolContext, expand_template};
pub use i18n::{Catalog, DEFAULT_LOCALE, FilesystemLocaleSource, LocaleInfo, LocaleSource};
pub use keymap::{ActionCategory, KeyShortcut, ShortcutRegistry};
pub use platform::{
    PlatformKind, config_dir, current_platform, open_file_default, open_in_editor,
    open_in_git_bash, open_in_powershell, open_url, primary_modifier_label, reveal_in_file_manager,
};
pub use settings::{
    AppSettings, DefaultPullMode, DiffViewMode, FileFilterSettings, LayoutRatios, PaneVisibility,
    Perspective, RepoBookmark, RepoGroup, ToolbarGroupsVisibility, UpdateSettings,
    WindowBoundsState,
};
pub use syntax::{SyntaxTokenKind, highlight_line, is_image_path};
pub use theme::{
    ColorRgba, PathFinderPalette, ResolvedThemeMode, ThemePreference, detect_system_dark_mode,
    resolve_theme_mode,
};

pub const APP_NAME: &str = "Pathfinder";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHOR_NAME: &str = "bariskisir";
pub const AUTHOR_URL: &str = "https://www.bariskisir.com";
pub const DEFAULT_REPO_OWNER: &str = "bariskisir";
pub const DEFAULT_REPO_NAME: &str = "pathfinder";
pub const REPO_URL: &str = "https://github.com/bariskisir/pathfinder";
pub const RELEASES_URL: &str = "https://github.com/bariskisir/pathfinder/releases";
pub const ISSUES_URL: &str = "https://github.com/bariskisir/pathfinder/issues";
