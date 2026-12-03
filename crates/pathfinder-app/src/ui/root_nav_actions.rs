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
        this.set_perspective(Perspective::LogGraph, cx);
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
    .on_action(cx.listener(|this, _: &CloseModalOrMenu, _, cx| {
        let had_overlay = this.open_menu.is_some()
            || this.context_menu.is_some()
            || this.modal != ActiveModal::None;
        this.open_menu = None;
        this.context_menu = None;
        this.modal = ActiveModal::None;
        if !had_overlay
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
    .on_action(cx.listener(|this, _: &MoveSelectionUp, _, cx| {
        this.move_selection(-1, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionDown, _, cx| {
        this.move_selection(1, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionPageUp, _, cx| {
        this.move_selection(-15, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionPageDown, _, cx| {
        this.move_selection(15, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionHome, _, cx| {
        this.move_selection(isize::MIN / 4, cx);
    }))
    .on_action(cx.listener(|this, _: &MoveSelectionEnd, _, cx| {
        this.move_selection(isize::MAX / 4, cx);
    }))
    .on_action(cx.listener(|this, _: &ActivateSelection, w, cx| {
        this.activate_selection(w, cx);
    }))
    .on_action(cx.listener(|this, _: &SelectAllFiles, _, cx| {
        this.select_all_files(cx);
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
        this.open_modal_with_defaults(
            ActiveModal::CreateTag {
                target: None,
                annotated: true,
                gpg_sign: false,
            },
            ("Tag", "v0.1.0"),
            ("Message", ""),
            ("Target", "HEAD"),
            w,
            cx,
        );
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
