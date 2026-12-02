use super::{ActionCategory, KeyShortcut};

pub(super) fn primary_shortcuts() -> Vec<KeyShortcut> {
    vec![
        KeyShortcut {
            id: "repo.open",
            category: ActionCategory::Repository,
            label: "Open Repository",
            gpui_keystroke: "secondary-o",
        },
        KeyShortcut {
            id: "repo.clone",
            category: ActionCategory::Repository,
            label: "Clone Repository",
            gpui_keystroke: "secondary-shift-o",
        },
        KeyShortcut {
            id: "repo.refresh",
            category: ActionCategory::Repository,
            label: "Refresh Repository",
            gpui_keystroke: "f5",
        },
        KeyShortcut {
            id: "edit.preferences",
            category: ActionCategory::Repository,
            label: "Preferences",
            gpui_keystroke: "secondary-,",
        },
        KeyShortcut {
            id: "local.stage",
            category: ActionCategory::Local,
            label: "Stage Selected Files",
            gpui_keystroke: "secondary-t",
        },
        KeyShortcut {
            id: "local.unstage",
            category: ActionCategory::Local,
            label: "Unstage Selected Files",
            gpui_keystroke: "secondary-shift-t",
        },
        KeyShortcut {
            id: "local.stage_all",
            category: ActionCategory::Local,
            label: "Stage All Changes",
            gpui_keystroke: "secondary-shift-a",
        },
        KeyShortcut {
            id: "local.commit",
            category: ActionCategory::Local,
            label: "Commit",
            gpui_keystroke: "secondary-k",
        },
        KeyShortcut {
            id: "local.stash",
            category: ActionCategory::Local,
            label: "Save Stash",
            gpui_keystroke: "secondary-shift-s",
        },
        KeyShortcut {
            id: "local.discard",
            category: ActionCategory::Local,
            label: "Discard Changes",
            gpui_keystroke: "secondary-shift-z",
        },
        KeyShortcut {
            id: "local.ignore",
            category: ActionCategory::Local,
            label: "Add Ignore Rule",
            gpui_keystroke: "secondary-i",
        },
        KeyShortcut {
            id: "local.index_editor",
            category: ActionCategory::Local,
            label: "Open Index Editor",
            gpui_keystroke: "secondary-shift-i",
        },
        KeyShortcut {
            id: "local.compare",
            category: ActionCategory::Local,
            label: "Compare Refs / Diff",
            gpui_keystroke: "f4",
        },
        KeyShortcut {
            id: "remote.fetch",
            category: ActionCategory::Remote,
            label: "Fetch All",
            gpui_keystroke: "secondary-shift-f",
        },
        KeyShortcut {
            id: "remote.pull",
            category: ActionCategory::Remote,
            label: "Pull",
            gpui_keystroke: "secondary-p",
        },
        KeyShortcut {
            id: "remote.push",
            category: ActionCategory::Remote,
            label: "Push",
            gpui_keystroke: "secondary-u",
        },
        KeyShortcut {
            id: "remote.sync",
            category: ActionCategory::Remote,
            label: "Synchronize (Pull + Push)",
            gpui_keystroke: "secondary-shift-u",
        },
        KeyShortcut {
            id: "branch.create",
            category: ActionCategory::Branch,
            label: "Add Branch",
            gpui_keystroke: "f7",
        },
        KeyShortcut {
            id: "branch.checkout",
            category: ActionCategory::Branch,
            label: "Check Out Branch / Ref",
            gpui_keystroke: "secondary-g",
        },
        KeyShortcut {
            id: "branch.merge",
            category: ActionCategory::Branch,
            label: "Merge Branch",
            gpui_keystroke: "secondary-m",
        },
        KeyShortcut {
            id: "branch.rebase",
            category: ActionCategory::Branch,
            label: "Rebase Branch",
            gpui_keystroke: "secondary-shift-r",
        },
        KeyShortcut {
            id: "query.log",
            category: ActionCategory::Query,
            label: "Open Log / Commit Graph",
            gpui_keystroke: "secondary-l",
        },
        KeyShortcut {
            id: "query.file_history",
            category: ActionCategory::Query,
            label: "Open File History",
            gpui_keystroke: "secondary-shift-l",
        },
        KeyShortcut {
            id: "query.blame",
            category: ActionCategory::Query,
            label: "Blame Selected File",
            gpui_keystroke: "secondary-shift-b",
        },
        KeyShortcut {
            id: "query.search",
            category: ActionCategory::Query,
            label: "Focus File Filter",
            gpui_keystroke: "secondary-f",
        },
        KeyShortcut {
            id: "query.grep",
            category: ActionCategory::Query,
            label: "Search in Repository (git grep)",
            gpui_keystroke: "secondary-shift-g",
        },
    ]
}
