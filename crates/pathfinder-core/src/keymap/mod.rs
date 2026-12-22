//! Canonical keyboard shortcut catalog, platform formatting, and scope metadata.

mod branch_query_entries;
mod entries;
mod nav_entries;
mod view_entries;

use crate::platform::PlatformKind;
use crate::platform::current_platform;
use serde::Deserialize;
use serde::Serialize;

/// Logical menu or specialized-view category shown in `Preferences -> Keyboard Shortcuts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionCategory {
    Repository,
    Edit,
    View,
    Remote,
    Local,
    Branch,
    Review,
    Query,
    Tools,
    Window,
    Help,
    Changes,
    LogGraph,
    FileCompare,
    IndexEditor,
    ConflictSolver,
    Blame,
}

/// Keymap focus scope used to prevent conflicting default bindings within the same context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutScope {
    MainWindow,
    Changes,
    LogGraph,
    FileCompare,
    IndexEditor,
    ConflictSolver,
    Blame,
}

impl ActionCategory {
    /// Human-readable category name.
    pub fn label(self) -> &'static str {
        match self {
            ActionCategory::Repository => "Repository",
            ActionCategory::Edit => "Edit",
            ActionCategory::View => "View",
            ActionCategory::Remote => "Remote",
            ActionCategory::Local => "Local",
            ActionCategory::Branch => "Branch",
            ActionCategory::Review => "Review",
            ActionCategory::Query => "Query",
            ActionCategory::Tools => "Tools",
            ActionCategory::Window => "Window",
            ActionCategory::Help => "Help",
            ActionCategory::Changes => "Changes",
            ActionCategory::LogGraph => "Log Graph",
            ActionCategory::FileCompare => "File Compare",
            ActionCategory::IndexEditor => "Index Editor",
            ActionCategory::ConflictSolver => "Conflict Solver",
            ActionCategory::Blame => "Blame",
        }
    }

    /// Focus scope in which shortcuts of this category are active.
    pub fn scope(self) -> ShortcutScope {
        match self {
            ActionCategory::Repository
            | ActionCategory::Edit
            | ActionCategory::View
            | ActionCategory::Remote
            | ActionCategory::Local
            | ActionCategory::Branch
            | ActionCategory::Review
            | ActionCategory::Query
            | ActionCategory::Tools
            | ActionCategory::Window
            | ActionCategory::Help => ShortcutScope::MainWindow,
            ActionCategory::Changes => ShortcutScope::Changes,
            ActionCategory::LogGraph => ShortcutScope::LogGraph,
            ActionCategory::FileCompare => ShortcutScope::FileCompare,
            ActionCategory::IndexEditor => ShortcutScope::IndexEditor,
            ActionCategory::ConflictSolver => ShortcutScope::ConflictSolver,
            ActionCategory::Blame => ShortcutScope::Blame,
        }
    }
}

/// Single keyboard shortcut entry exposed in `ShortcutRegistry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyShortcut {
    pub id: &'static str,
    pub category: ActionCategory,
    pub label: &'static str,
    /// GPUI keystroke expression using `secondary-` for cross-platform Ctrl/Cmd,
    /// or an empty string when unassigned by default.
    pub gpui_keystroke: &'static str,
}

impl KeyShortcut {
    /// Formats this shortcut using platform-native modifier glyphs (`⌘` on macOS, `Ctrl+` elsewhere).
    pub fn display_for_platform(&self, platform: PlatformKind) -> String {
        if self.gpui_keystroke.is_empty() {
            return String::new();
        }
        let primary = match platform {
            PlatformKind::MacOs => "⌘",
            PlatformKind::Windows | PlatformKind::Linux => "Ctrl+",
        };
        let shift = match platform {
            PlatformKind::MacOs => "⇧",
            PlatformKind::Windows | PlatformKind::Linux => "Shift+",
        };
        let alt = match platform {
            PlatformKind::MacOs => "⌥",
            PlatformKind::Windows | PlatformKind::Linux => "Alt+",
        };

        let mut out = String::new();
        let mut parts = self.gpui_keystroke.split('-').peekable();
        while let Some(part) = parts.next() {
            // Trailing literal `-` (e.g. `secondary--` -> Ctrl+-)
            if part.is_empty() && parts.peek() == Some(&"") {
                let _ = parts.next();
                out.push('-');
                continue;
            }
            match part {
                "secondary" => out.push_str(primary),
                "shift" => out.push_str(shift),
                "alt" => out.push_str(alt),
                "up" => out.push('↑'),
                "down" => out.push('↓'),
                "left" => out.push('←'),
                "right" => out.push('→'),
                "enter" | "return" => out.push_str("Enter"),
                "pageup" => out.push_str("PgUp"),
                "pagedown" => out.push_str("PgDn"),
                "home" => out.push_str("Home"),
                "end" => out.push_str("End"),
                "insert" => out.push_str("Insert"),
                "delete" => out.push_str("Delete"),
                "backspace" => out.push_str("Backspace"),
                "tab" => out.push_str("Tab"),
                "escape" => out.push_str("Esc"),
                other => out.push_str(&other.to_uppercase()),
            }
        }
        out
    }

    /// Formats this shortcut for the current host operating system.
    pub fn display(&self) -> String {
        self.display_for_platform(current_platform())
    }
}

/// Canonical keyboard shortcut table.
pub struct ShortcutRegistry;

impl ShortcutRegistry {
    /// Returns every registered shortcut across all workspace categories and views.
    pub fn all() -> Vec<KeyShortcut> {
        let mut out = entries::primary_shortcuts();
        out.extend(branch_query_entries::branch_query_window_help_shortcuts());
        out.extend(nav_entries::nav_and_extra_shortcuts());
        out.extend(view_entries::specialized_view_shortcuts());
        out
    }

    /// Looks up a single shortcut entry by stable identifier.
    pub fn by_id(id: &str) -> Option<KeyShortcut> {
        Self::all().into_iter().find(|s| s.id == id)
    }
}
