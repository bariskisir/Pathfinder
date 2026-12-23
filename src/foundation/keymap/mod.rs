mod branch_query_entries;
mod entries;
mod nav_entries;
mod view_entries;

use crate::foundation::platform::PlatformKind;
use crate::foundation::platform::current_platform;
use serde::Deserialize;
use serde::Serialize;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyShortcut {
    pub id: &'static str,
    pub category: ActionCategory,
    pub label: &'static str,

    pub gpui_keystroke: &'static str,
}

impl KeyShortcut {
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

    pub fn display(&self) -> String {
        self.display_for_platform(current_platform())
    }
}

pub struct ShortcutRegistry;

impl ShortcutRegistry {
    pub fn all() -> Vec<KeyShortcut> {
        let mut out = entries::primary_shortcuts();
        out.extend(branch_query_entries::branch_query_window_help_shortcuts());
        out.extend(nav_entries::nav_and_extra_shortcuts());
        out.extend(view_entries::specialized_view_shortcuts());
        out
    }

    pub fn by_id(id: &str) -> Option<KeyShortcut> {
        Self::all().into_iter().find(|s| s.id == id)
    }
}
