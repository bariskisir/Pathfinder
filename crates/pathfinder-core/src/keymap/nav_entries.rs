//! Perspective switching, list navigation, and core window lifecycle shortcuts.

use super::ActionCategory;
use super::KeyShortcut;

const fn ks(
    id: &'static str,
    category: ActionCategory,
    label: &'static str,
    key: &'static str,
) -> KeyShortcut {
    KeyShortcut {
        id,
        category,
        label,
        gpui_keystroke: key,
    }
}

pub(super) fn nav_and_extra_shortcuts() -> Vec<KeyShortcut> {
    use ActionCategory::*;
    vec![
        ks(
            "view.working_tree",
            View,
            "Working Tree Perspective",
            "alt-1",
        ),
        ks("view.review", View, "Review Perspective", "alt-2"),
        ks("view.workflow", View, "Workflow Perspective", "alt-3"),
        ks("view.log_graph", View, "Log Graph Perspective", "alt-4"),
        ks(
            "window.close_tab",
            Window,
            "Close Repository Tab",
            "secondary-w",
        ),
        ks(
            "view.toggle_output",
            View,
            "Toggle Output Console",
            "secondary-`",
        ),
        ks("nav.up", View, "Select Previous Item", "up"),
        ks("nav.down", View, "Select Next Item", "down"),
        ks("nav.extend_up", View, "Extend Selection Up", "shift-up"),
        ks(
            "nav.extend_down",
            View,
            "Extend Selection Down",
            "shift-down",
        ),
        ks("files.select_all", Local, "Select All Files", "secondary-a"),
        ks(
            "nav.activate",
            View,
            "Open / Activate Selected Item",
            "enter",
        ),
        ks("nav.page_up", View, "Page Up in Active List", "pageup"),
        ks(
            "nav.page_down",
            View,
            "Page Down in Active List",
            "pagedown",
        ),
        ks("nav.home", View, "Jump to First Item", "home"),
        ks("nav.end", View, "Jump to Last Item", "end"),
        ks("view.prev_change", View, "Previous Change", "shift-f6"),
        ks("view.next_change", View, "Next Change", "f6"),
        ks("app.quit", Window, "Quit Pathfinder", "secondary-q"),
    ]
}
