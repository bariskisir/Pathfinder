use gpui_kit::{App, KeyBinding};

gpui_kit::actions!(
    pathfinder,
    [
        OpenRepo,
        CloneRepo,
        InitRepo,
        RefreshRepo,
        CloseTab,
        OpenPreferences,
        OpenRepoSettings,
        StageSelected,
        UnstageSelected,
        StageAll,
        UnstageAll,
        FocusCommit,
        DiscardSelected,
        OpenSaveStash,
        OpenIgnoreDialog,
        FetchAll,
        PullDefault,
        PushDefault,
        SyncRepo,
        OpenCreateBranch,
        OpenCheckoutDialog,
        OpenMergeDialog,
        OpenRebaseDialog,
        OpenLogPerspective,
        OpenWorkingTreePerspective,
        OpenReviewPerspective,
        OpenWorkflowPerspective,
        ToggleOutputPane,
        OpenFileHistory,
        OpenBlameSelected,
        FocusFileFilter,
        OpenGrepSearch,
        OpenConflictSolver,
        OpenIndexEditor,
        OpenInteractiveRebase,
        OpenReflog,
        OpenCompareRefs,
        OpenBisect,
        OpenGitFlow,
        OpenSubmodules,
        OpenWorktrees,
        CheckForUpdates,
        CloseModalOrMenu,
        QuitApp,
        MoveSelectionUp,
        MoveSelectionDown,
        MoveSelectionPageUp,
        MoveSelectionPageDown,
        MoveSelectionHome,
        MoveSelectionEnd,
        ActivateSelection,
        SelectAllFiles,
        ExtendSelectionUp,
        ExtendSelectionDown,
        OpenCommandPalette,
        OpenFindObject,
        PrevDiffChange,
        NextDiffChange,
        OpenAddTag,
        ClearOutputLog,
        SaveActiveEditor,
    ]
);

#[cfg(target_os = "macos")]
macro_rules! pk {
    ($suffix:literal) => {
        concat!("cmd-", $suffix)
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! pk {
    ($suffix:literal) => {
        concat!("ctrl-", $suffix)
    };
}

/// Registers cross-platform keyboard shortcuts (`ctrl-` on Win/Linux, `cmd-` on macOS).
/// Workspace shortcuts require `PathfinderWorkspace` so opening any modal blocks keyboard
/// pass-through to workspace actions beneath it.
pub fn bind_shortcuts(cx: &mut App) {
    let ws = Some("PathfinderWorkspace");
    let ws_no_input = Some("PathfinderWorkspace && !Input");
    cx.bind_keys([
        KeyBinding::new(pk!("o"), OpenRepo, ws),
        KeyBinding::new(pk!("shift-o"), CloneRepo, ws),
        KeyBinding::new(pk!("shift-n"), InitRepo, ws),
        KeyBinding::new("f5", RefreshRepo, ws),
        KeyBinding::new(pk!("w"), CloseTab, ws),
        KeyBinding::new(pk!(","), OpenPreferences, ws),
        KeyBinding::new(pk!("alt-,"), OpenRepoSettings, ws),
        KeyBinding::new(pk!("t"), StageSelected, ws),
        KeyBinding::new(pk!("shift-t"), UnstageSelected, ws),
        KeyBinding::new(pk!("shift-a"), StageAll, ws),
        KeyBinding::new(pk!("alt-a"), UnstageAll, ws),
        KeyBinding::new(pk!("k"), FocusCommit, ws),
        KeyBinding::new(pk!("shift-s"), OpenSaveStash, ws),
        KeyBinding::new(pk!("shift-z"), DiscardSelected, ws),
        KeyBinding::new(pk!("i"), OpenIgnoreDialog, ws),
        KeyBinding::new(pk!("shift-i"), OpenIndexEditor, ws),
        KeyBinding::new(pk!("alt-c"), OpenConflictSolver, ws),
        KeyBinding::new("f4", OpenCompareRefs, ws),
        KeyBinding::new(pk!("shift-f"), FetchAll, ws),
        KeyBinding::new(pk!("p"), PullDefault, ws),
        KeyBinding::new(pk!("u"), PushDefault, ws),
        KeyBinding::new(pk!("shift-u"), SyncRepo, ws),
        KeyBinding::new("f7", OpenCreateBranch, ws),
        KeyBinding::new("shift-f7", OpenAddTag, ws),
        KeyBinding::new("shift-f6", PrevDiffChange, ws),
        KeyBinding::new("f6", NextDiffChange, ws),
        KeyBinding::new(pk!("s"), SaveActiveEditor, ws),
        KeyBinding::new(pk!("shift-p"), OpenCommandPalette, ws),
        KeyBinding::new(pk!("alt-p"), OpenFindObject, ws),
        KeyBinding::new(pk!("backspace"), ClearOutputLog, ws_no_input),
        KeyBinding::new(pk!("g"), OpenCheckoutDialog, ws),
        KeyBinding::new(pk!("m"), OpenMergeDialog, ws),
        KeyBinding::new(pk!("shift-r"), OpenRebaseDialog, ws),
        KeyBinding::new(pk!("l"), OpenLogPerspective, ws),
        KeyBinding::new(pk!("shift-l"), OpenFileHistory, ws),
        KeyBinding::new(pk!("shift-b"), OpenBlameSelected, ws),
        KeyBinding::new(pk!("f"), FocusFileFilter, ws),
        KeyBinding::new(pk!("shift-g"), OpenGrepSearch, ws),
        KeyBinding::new(pk!("alt-r"), OpenReflog, ws),
        KeyBinding::new(pk!("`"), ToggleOutputPane, ws),
        KeyBinding::new("alt-1", OpenWorkingTreePerspective, ws),
        KeyBinding::new("alt-2", OpenReviewPerspective, ws),
        KeyBinding::new("alt-3", OpenWorkflowPerspective, ws),
        KeyBinding::new("alt-4", OpenLogPerspective, ws),
        KeyBinding::new("escape", CloseModalOrMenu, None),
        KeyBinding::new(pk!("q"), QuitApp, None),
        // Keyboard list & graph navigation and multi-select (disabled whenever an Input/Textarea is focused)
        KeyBinding::new(pk!("a"), SelectAllFiles, ws_no_input),
        KeyBinding::new("up", MoveSelectionUp, ws_no_input),
        KeyBinding::new("down", MoveSelectionDown, ws_no_input),
        KeyBinding::new("shift-up", ExtendSelectionUp, ws_no_input),
        KeyBinding::new("shift-down", ExtendSelectionDown, ws_no_input),
        KeyBinding::new("pageup", MoveSelectionPageUp, ws_no_input),
        KeyBinding::new("pagedown", MoveSelectionPageDown, ws_no_input),
        KeyBinding::new("home", MoveSelectionHome, ws_no_input),
        KeyBinding::new("end", MoveSelectionEnd, ws_no_input),
        KeyBinding::new("enter", ActivateSelection, ws_no_input),
    ]);
}
