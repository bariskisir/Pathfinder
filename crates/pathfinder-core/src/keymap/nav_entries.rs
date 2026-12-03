use super::{ActionCategory, KeyShortcut};

pub(super) fn nav_and_extra_shortcuts() -> Vec<KeyShortcut> {
    vec![
        KeyShortcut {
            id: "view.working_tree",
            category: ActionCategory::View,
            label: "Working Tree Perspective",
            gpui_keystroke: "alt-1",
        },
        KeyShortcut {
            id: "view.review",
            category: ActionCategory::View,
            label: "Review Perspective",
            gpui_keystroke: "alt-2",
        },
        KeyShortcut {
            id: "view.workflow",
            category: ActionCategory::View,
            label: "Workflow Perspective",
            gpui_keystroke: "alt-3",
        },
        KeyShortcut {
            id: "view.log_graph",
            category: ActionCategory::View,
            label: "Log Graph Perspective",
            gpui_keystroke: "alt-4",
        },
        KeyShortcut {
            id: "window.close_tab",
            category: ActionCategory::Window,
            label: "Close Repository Tab",
            gpui_keystroke: "secondary-w",
        },
        KeyShortcut {
            id: "view.toggle_output",
            category: ActionCategory::View,
            label: "Toggle Output Console",
            gpui_keystroke: "secondary-`",
        },
        KeyShortcut {
            id: "nav.up",
            category: ActionCategory::View,
            label: "Select Previous Item",
            gpui_keystroke: "up",
        },
        KeyShortcut {
            id: "nav.down",
            category: ActionCategory::View,
            label: "Select Next Item",
            gpui_keystroke: "down",
        },
        KeyShortcut {
            id: "nav.extend_up",
            category: ActionCategory::View,
            label: "Extend Selection Up",
            gpui_keystroke: "shift-up",
        },
        KeyShortcut {
            id: "nav.extend_down",
            category: ActionCategory::View,
            label: "Extend Selection Down",
            gpui_keystroke: "shift-down",
        },
        KeyShortcut {
            id: "files.select_all",
            category: ActionCategory::Local,
            label: "Select All Files",
            gpui_keystroke: "secondary-a",
        },
        KeyShortcut {
            id: "nav.activate",
            category: ActionCategory::View,
            label: "Open / Activate Selected Item",
            gpui_keystroke: "enter",
        },
        KeyShortcut {
            id: "nav.page_up",
            category: ActionCategory::View,
            label: "Page Up in Active List",
            gpui_keystroke: "pageup",
        },
        KeyShortcut {
            id: "nav.page_down",
            category: ActionCategory::View,
            label: "Page Down in Active List",
            gpui_keystroke: "pagedown",
        },
        KeyShortcut {
            id: "nav.home",
            category: ActionCategory::View,
            label: "Jump to First Item",
            gpui_keystroke: "home",
        },
        KeyShortcut {
            id: "nav.end",
            category: ActionCategory::View,
            label: "Jump to Last Item",
            gpui_keystroke: "end",
        },
        KeyShortcut {
            id: "local.unstage_all",
            category: ActionCategory::Local,
            label: "Unstage All Changes",
            gpui_keystroke: "secondary-alt-a",
        },
        KeyShortcut {
            id: "local.conflict_solver",
            category: ActionCategory::Local,
            label: "Open Conflict Solver",
            gpui_keystroke: "secondary-alt-c",
        },
        KeyShortcut {
            id: "query.reflog",
            category: ActionCategory::Query,
            label: "Open Reflog Explorer",
            gpui_keystroke: "secondary-alt-r",
        },
        KeyShortcut {
            id: "repo.settings",
            category: ActionCategory::Repository,
            label: "Repository Settings",
            gpui_keystroke: "secondary-alt-,",
        },
        KeyShortcut {
            id: "view.prev_change",
            category: ActionCategory::View,
            label: "Previous Change",
            gpui_keystroke: "shift-f6",
        },
        KeyShortcut {
            id: "view.next_change",
            category: ActionCategory::View,
            label: "Next Change",
            gpui_keystroke: "f6",
        },
        KeyShortcut {
            id: "branch.add_tag",
            category: ActionCategory::Branch,
            label: "Add Tag",
            gpui_keystroke: "shift-f7",
        },
        KeyShortcut {
            id: "edit.clear_output",
            category: ActionCategory::View,
            label: "Clear Output Console",
            gpui_keystroke: "secondary-backspace",
        },
        KeyShortcut {
            id: "help.find_command",
            category: ActionCategory::Window,
            label: "Find Command (Command Palette)",
            gpui_keystroke: "secondary-shift-p",
        },
        KeyShortcut {
            id: "help.find_object",
            category: ActionCategory::Query,
            label: "Find Object (Files / Refs / Commits)",
            gpui_keystroke: "secondary-alt-p",
        },
        KeyShortcut {
            id: "app.quit",
            category: ActionCategory::Window,
            label: "Quit Pathfinder",
            gpui_keystroke: "secondary-q",
        },
    ]
}
