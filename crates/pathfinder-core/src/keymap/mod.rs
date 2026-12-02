mod entries;
mod nav_entries;

#[cfg(test)]
mod tests;

use crate::platform::{PlatformKind, current_platform};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionCategory {
    Repository,
    Local,
    Remote,
    Branch,
    Query,
    View,
    Window,
}

impl ActionCategory {
    pub fn label(self) -> &'static str {
        match self {
            ActionCategory::Repository => "Repository",
            ActionCategory::Local => "Local",
            ActionCategory::Remote => "Remote",
            ActionCategory::Branch => "Branch",
            ActionCategory::Query => "Query",
            ActionCategory::View => "View",
            ActionCategory::Window => "Window",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyShortcut {
    pub id: &'static str,
    pub category: ActionCategory,
    pub label: &'static str,
    /// GPUI keystroke expression using `secondary-` for cross-platform Ctrl/Cmd.
    pub gpui_keystroke: &'static str,
}

impl KeyShortcut {
    pub fn display_for_platform(&self, platform: PlatformKind) -> String {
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
        for part in self.gpui_keystroke.split('-') {
            match part {
                "secondary" => out.push_str(primary),
                "shift" => out.push_str(shift),
                "alt" => out.push_str(alt),
                "up" => out.push('↑'),
                "down" => out.push('↓'),
                "enter" => out.push_str("Enter"),
                "pageup" => out.push_str("PgUp"),
                "pagedown" => out.push_str("PgDn"),
                "home" => out.push_str("Home"),
                "end" => out.push_str("End"),
                other => out.push_str(&other.to_uppercase()),
            }
        }
        out
    }

    pub fn display(&self) -> String {
        self.display_for_platform(current_platform())
    }
}

/// Canonical keyboard shortcut table.
pub struct ShortcutRegistry;

impl ShortcutRegistry {
    pub fn all() -> Vec<KeyShortcut> {
        let mut out = entries::primary_shortcuts();
        out.extend(nav_entries::nav_and_extra_shortcuts());
        out
    }

    pub fn by_id(id: &str) -> Option<KeyShortcut> {
        Self::all().into_iter().find(|s| s.id == id)
    }
}
