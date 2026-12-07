//! Interactive column-drag resizing, split-pane layout persistence, and layout reset.

use crate::state::{ColumnResizeDrag, ColumnResizeTarget, PathFinderApp};
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::{App, Context, Entity, Pixels, Window};

impl PathFinderApp {
    /// Returns the persisted pixel width for a resizable table column.
    pub fn column_width(&self, target: ColumnResizeTarget) -> f32 {
        let w = &self.settings.column_widths;
        match target {
            ColumnResizeTarget::FilesName => w.files_name_px.clamp(90.0, 620.0),
            ColumnResizeTarget::FilesState => w.files_state_px.clamp(70.0, 320.0),
            ColumnResizeTarget::CommitFilesName => w.commit_files_name_px.clamp(80.0, 480.0),
            ColumnResizeTarget::CommitFilesMod => w.commit_files_mod_px.clamp(60.0, 240.0),
            ColumnResizeTarget::PrefsLowLevelKey => w.prefs_ll_key_px.clamp(140.0, 520.0),
            ColumnResizeTarget::PrefsShortcutCommand => w.prefs_sc_action_px.clamp(140.0, 460.0),
            ColumnResizeTarget::PrefsShortcutBinding => w.prefs_sc_cat_px.clamp(80.0, 260.0),
        }
    }

    /// Starts an interactive column-width drag from a table column divider.
    pub fn start_column_resize(
        &mut self,
        target: ColumnResizeTarget,
        start_x: f32,
        cx: &mut Context<Self>,
    ) {
        self.active_col_resize = Some(ColumnResizeDrag {
            target,
            start_x,
            start_width: self.column_width(target),
        });
        cx.notify();
    }

    /// Updates the dragged table column width live while moving the mouse.
    pub fn update_column_resize(&mut self, current_x: f32, cx: &mut Context<Self>) {
        let Some(drag) = self.active_col_resize else {
            return;
        };
        let next = drag.start_width + (current_x - drag.start_x);
        let w = &mut self.settings.column_widths;
        let changed = match drag.target {
            ColumnResizeTarget::FilesName => {
                update_clamped(&mut w.files_name_px, next, 90.0, 620.0)
            }
            ColumnResizeTarget::FilesState => {
                update_clamped(&mut w.files_state_px, next, 70.0, 320.0)
            }
            ColumnResizeTarget::CommitFilesName => {
                update_clamped(&mut w.commit_files_name_px, next, 80.0, 480.0)
            }
            ColumnResizeTarget::CommitFilesMod => {
                update_clamped(&mut w.commit_files_mod_px, next, 60.0, 240.0)
            }
            ColumnResizeTarget::PrefsLowLevelKey => {
                update_clamped(&mut w.prefs_ll_key_px, next, 140.0, 520.0)
            }
            ColumnResizeTarget::PrefsShortcutCommand => {
                update_clamped(&mut w.prefs_sc_action_px, next, 140.0, 460.0)
            }
            ColumnResizeTarget::PrefsShortcutBinding => {
                update_clamped(&mut w.prefs_sc_cat_px, next, 80.0, 260.0)
            }
        };
        if changed {
            cx.notify();
        }
    }

    /// Finishes an active column-width drag and saves the new widths to `settings.json`.
    pub fn finish_column_resize(&mut self, cx: &mut Context<Self>) {
        if self.active_col_resize.take().is_some() {
            self.persist_settings();
            cx.notify();
        }
    }

    /// Updates a persisted `LayoutRatios` field if it changed meaningfully and saves settings.
    pub fn persist_layout_update(
        &mut self,
        update: impl FnOnce(&mut pathfinder_core::LayoutRatios) -> bool,
    ) {
        if update(&mut self.settings.layout_ratios) {
            self.persist_settings();
        }
    }

    /// Resets all pane visibility, split ratios, and table column widths to defaults and
    /// bumps `layout_reset_epoch` so live resizable containers immediately re-initialize.
    pub fn reset_layout_and_columns(&mut self, cx: &mut Context<Self>) {
        self.settings.reset_layout();
        self.ci_show_file_paths = self.settings.ci_show_file_paths;
        self.ci_hide_file_list = self.settings.ci_hide_file_list;
        self.ci_meta_expanded = self.settings.ci_meta_expanded;
        self.active_repo_dirs_expanded = self.settings.active_repo_dirs_expanded;
        self.layout_reset_epoch = self.layout_reset_epoch.wrapping_add(1);
        self.persist_settings();
        cx.notify();
    }
}

/// Assigns `value.clamp(min, max)` to `slot` and returns `true` when it changed by >= 0.5px.
pub(crate) fn update_clamped(slot: &mut f32, value: f32, min: f32, max: f32) -> bool {
    if !value.is_finite() {
        return false;
    }
    let clamped = value.clamp(min, max);
    if (*slot - clamped).abs() >= 0.5 {
        *slot = clamped;
        true
    } else {
        false
    }
}

/// Builds a `ResizablePanelGroup::on_resize` callback that persists updated split sizes.
pub(crate) fn on_split_resize(
    app: Entity<PathFinderApp>,
    update: impl Fn(&[Pixels], &mut pathfinder_core::LayoutRatios) -> bool + 'static,
) -> impl Fn(&Entity<ResizableState>, &mut Window, &mut App) + 'static {
    move |state, _window, cx| {
        let sizes = state.read(cx).sizes().to_vec();
        app.update(cx, |this, _cx| {
            this.persist_layout_update(|lr| update(&sizes, lr));
        });
    }
}
