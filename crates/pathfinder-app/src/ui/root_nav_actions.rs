use crate::actions::*;
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use gpui_kit::{Context, Div, InteractiveElement, Stateful};
use pathfinder_core::Perspective;

/// Attaches perspective, query, special-view, overlay, and list-navigation action handlers.
pub(super) fn wire_navigation_actions(
    root: Stateful<Div>,
    cx: &mut Context<PathFinderApp>,
) -> Stateful<Div> {
    root.on_action(cx.listener(|this, _: &OpenWorkingTreePerspective, _, cx| {
        this.set_perspective(Perspective::WorkingTree, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenReviewPerspective, _, cx| {
        this.set_perspective(Perspective::Review, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenWorkflowPerspective, _, cx| {
        this.set_perspective(Perspective::Workflow, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenLogPerspective, _, cx| {
        this.shortcut_open_log(cx);
    }))
    .on_action(cx.listener(|this, _: &ToggleOutputPane, _, cx| {
        this.toggle_output_pane(cx);
    }))
    .on_action(cx.listener(|this, _: &OpenFileHistory, _, cx| {
        this.open_file_history(None, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenBlameSelected, _, cx| {
        this.open_blame(None, None, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenGrepSearch, w, cx| {
        this.open_grep_search(w, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenInvestigate, w, cx| {
        this.open_investigate_view(None, w, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenReviewBoard, w, cx| {
        this.open_review_board(false, w, cx);
    }))
    .on_action(cx.listener(|this, _: &CreatePullRequest, w, cx| {
        this.open_review_board(true, w, cx);
    }))
    .on_action(cx.listener(|this, _: &SyncReviewBoard, w, cx| {
        if this
            .active_tab()
            .is_some_and(|tab| matches!(tab.special_view, ActiveSpecialView::ReviewBoard { .. }))
        {
            this.sync_review_board(cx);
        } else {
            this.open_review_board(false, w, cx);
        }
    }))
    .on_action(cx.listener(|this, _: &OpenReviewConfigure, w, cx| {
        this.open_review_configure_modal(w, cx);
    }))
    .on_action(cx.listener(|this, _: &NewWindow, w, cx| {
        this.open_new_window(w, cx);
    }))
    .on_action(cx.listener(|this, _: &StandardWindow, w, cx| {
        this.set_perspective(Perspective::WorkingTree, cx);
        if w.is_fullscreen() {
            w.toggle_fullscreen();
        }
        if w.is_maximized() {
            w.zoom_window();
        }
    }))
    .on_action(cx.listener(|_, _: &MaximizeWindow, w, _| {
        w.zoom_window();
    }))
    .on_action(cx.listener(|_, _: &MinimizeWindow, w, _| {
        w.minimize_window();
    }))
    .on_action(cx.listener(|_, _: &ToggleFullScreen, w, _| {
        w.toggle_fullscreen();
    }))
    .on_action(cx.listener(|this, _: &OpenCompareRefs, w, cx| {
        let selected = this.active_tab().and_then(|tab| {
            let path = tab.selected_files.first()?.clone();
            let is_conflict = tab
                .status
                .entries
                .iter()
                .find(|e| e.path == path)
                .is_some_and(|e| e.is_conflict);
            Some((path, is_conflict))
        });
        if let Some((path, is_conflict)) = selected {
            if is_conflict {
                this.open_conflict_solver(Some(path), cx);
            } else {
                this.open_file_compare(Some(path), cx);
            }
        } else {
            this.open_modal_with_defaults(
                ActiveModal::CompareRefs,
                ("Base", "HEAD~1"),
                ("Target", "HEAD"),
                ("", ""),
                w,
                cx,
            );
        }
    }))
    .on_action(cx.listener(|this, _: &OpenConflictSolver, _, cx| {
        this.open_conflict_solver(None, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenIndexEditor, w, cx| {
        this.open_index_editor(w, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenReflog, _, cx| this.open_reflog(cx)))
    .on_action(cx.listener(|this, _: &CheckForUpdates, _, cx| {
        this.check_for_updates_async(true, cx);
    }))
    .on_action(cx.listener(|this, _: &CloseModalOrMenu, w, cx| {
        if this.detail_windows.enabled && this.is_special_view_window(w) {
            if this.context_menu.take().is_some() {
                cx.notify();
                return;
            }
            this.close_special_view(cx);
            return;
        }
        let had_blocking_modal = this.has_blocking_main_modal();
        let had_overlay = this.open_menu.is_some()
            || this.open_toolbar_dropdown.is_some()
            || this.files_view_menu_open
            || this.journal_view_menu_open
            || this.changes_menu_open
            || this.changes_lang_picker_open
            || this.changes_find_open
            || this.changes_goto_line_open
            || this.context_menu.is_some()
            || had_blocking_modal;
        this.open_menu = None;
        this.open_toolbar_dropdown = None;
        this.files_view_menu_open = false;
        this.journal_view_menu_open = false;
        this.changes_menu_open = false;
        this.changes_lang_picker_open = false;
        this.changes_find_open = false;
        this.changes_goto_line_open = false;
        this.context_menu = None;
        if had_blocking_modal {
            this.close_inspector_modal(cx);
            return;
        }
        if !had_overlay
            && !this.detail_windows.enabled
            && this
                .active_tab()
                .is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
        {
            this.close_special_view(cx);
            return;
        }
        cx.notify();
    }))
    .on_action(cx.listener(|this, _: &QuitApp, w, cx| this.quit_app(w, cx)))
    .on_action(cx.listener(|this, _: &MoveSelectionUp, w, cx| {
        this.move_selection(-1, w, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionDown, w, cx| {
        this.move_selection(1, w, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionPageUp, w, cx| {
        this.move_selection(-15, w, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionPageDown, w, cx| {
        this.move_selection(15, w, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionHome, w, cx| {
        this.move_selection(isize::MIN / 4, w, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionEnd, w, cx| {
        this.move_selection(isize::MAX / 4, w, cx);
    }))
    .on_action(cx.listener(|this, _: &ActivateSelection, w, cx| {
        this.activate_selection(w, cx);
    }))
    .on_action(cx.listener(|this, _: &SelectAllFiles, w, cx| {
        if !this.is_special_view_window(w) {
            this.select_all_files(cx);
        }
    }))
    .on_action(cx.listener(|this, _: &ExtendSelectionUp, _, cx| {
        this.extend_file_selection(-1, cx);
    }))
    .on_action(cx.listener(|this, _: &ExtendSelectionDown, _, cx| {
        this.extend_file_selection(1, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenCommandPalette, w, cx| {
        this.open_command_palette(w, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenFindObject, w, cx| {
        this.open_find_object(w, cx);
    }))
    .on_action(cx.listener(|this, _: &PrevDiffChange, _, cx| {
        this.navigate_diff_change(-1, cx);
    }))
    .on_action(cx.listener(|this, _: &NextDiffChange, _, cx| {
        this.navigate_diff_change(1, cx);
    }))
    .on_action(cx.listener(|this, _: &OpenAddTag, w, cx| {
        this.shortcut_add_tag(w, cx);
    }))
    .on_action(cx.listener(|this, _: &ClearOutputLog, _, cx| {
        this.clear_output_log(cx);
    }))
    .on_action(cx.listener(|this, _: &SaveActiveEditor, _, cx| {
        let view = this.active_tab().map(|t| t.special_view.clone());
        match view {
            Some(ActiveSpecialView::FileCompare {
                editing_right: true,
                ..
            }) => this.save_file_compare_right(cx),
            Some(ActiveSpecialView::IndexEditor { .. }) => this.save_index_editor(cx),
            Some(ActiveSpecialView::ConflictSolver(_)) if this.conflict_manual_edit => {
                this.save_conflict_solver(false, cx);
            }
            _ => {}
        }
    }))
}
