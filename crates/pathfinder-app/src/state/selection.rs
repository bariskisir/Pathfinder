use crate::state::{ActiveSpecialView, FocusedPane, PathFinderApp};
use gpui_kit::Context;
use pathfinder_core::Perspective;
use pathfinder_git::DiffScope;

impl PathFinderApp {
    pub fn select_directory(&mut self, dir: Option<String>, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.selected_dir = dir;
        }
        cx.notify();
    }

    pub fn toggle_directory_expanded(&mut self, rel_path: String, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            if tab.expanded_dirs.contains(&rel_path) {
                tab.expanded_dirs.remove(&rel_path);
            } else {
                tab.expanded_dirs.insert(rel_path);
            }
        }
        cx.notify();
    }

    pub fn select_file(&mut self, path: String, multi: bool, cx: &mut Context<Self>) {
        self.hovered_gutter_block = None;
        let auto_scope = self.settings.diff_scope_automatic;
        let mut root_opt = None;
        if let Some(tab) = self.active_tab_mut() {
            root_opt = Some(tab.repo.root().to_path_buf());
            if multi {
                if let Some(pos) = tab.selected_files.iter().position(|p| p == &path) {
                    tab.selected_files.remove(pos);
                } else {
                    tab.selected_files.push(path.clone());
                }
            } else {
                tab.selected_files = vec![path.clone()];
            }
            if auto_scope {
                tab.diff_scope = DiffScope::WorkingTreeVsIndex;
            }
        }
        if let Some(root) = root_opt {
            self.file_selection_anchor = Some((root.clone(), path.clone()));
            self.file_selection_cursor = Some((root, path));
        }
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    /// Selects a contiguous range of visible Working Tree files from the current anchor
    /// to `target_path` (Shift+click, or Ctrl+Shift+click when `additive` is true).
    pub fn select_file_range(
        &mut self,
        target_path: String,
        additive: bool,
        cx: &mut Context<Self>,
    ) {
        let search = self.file_filter_input.read(cx).value().to_string();
        let filters = self.settings.file_filters.clone();
        let auto_scope = self.settings.diff_scope_automatic;
        let prev_anchor = self.file_selection_anchor.clone();
        let updated = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let root = tab.repo.root().to_path_buf();
            let (files, _) = tab.get_filtered_files(&filters, &search);
            let Some(target_idx) = files.iter().position(|f| f.path == target_path) else {
                drop(files);
                return self.select_file(target_path, additive, cx);
            };
            let anchor_idx = prev_anchor
                .as_ref()
                .filter(|(r, _)| r == &root)
                .and_then(|(_, p)| files.iter().position(|f| &f.path == p))
                .or_else(|| {
                    tab.selected_files
                        .first()
                        .and_then(|sel| files.iter().position(|f| &f.path == sel))
                })
                .unwrap_or(target_idx);
            let lo = anchor_idx.min(target_idx);
            let hi = anchor_idx.max(target_idx);
            if additive {
                for f in &files[lo..=hi] {
                    if !tab.selected_files.iter().any(|s| s == &f.path) {
                        tab.selected_files.push(f.path.clone());
                    }
                }
            } else {
                tab.selected_files = files[lo..=hi].iter().map(|f| f.path.clone()).collect();
            }
            if auto_scope {
                tab.diff_scope = DiffScope::WorkingTreeVsIndex;
            }
            (
                root,
                files[anchor_idx].path.clone(),
                files[target_idx].path.clone(),
            )
        };
        self.file_selection_anchor = Some((updated.0.clone(), updated.1));
        self.file_selection_cursor = Some((updated.0, updated.2));
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    /// Selects all currently visible (filtered) files in the Working Tree file table (`Ctrl+A`).
    pub fn select_all_files(&mut self, cx: &mut Context<Self>) {
        if self.has_blocking_main_modal() || self.open_menu.is_some() || self.context_menu.is_some()
        {
            return;
        }
        if !self.detail_windows.enabled
            && self
                .active_tab()
                .is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
        {
            return;
        }
        let wt_files_visible = match self.perspective {
            Perspective::WorkingTree | Perspective::Review => true,
            Perspective::Workflow => self
                .active_tab()
                .is_some_and(|t| t.workflow_show_working_tree),
            Perspective::LogGraph => false,
        };
        if !wt_files_visible
            || !matches!(self.focused_pane, FocusedPane::Files | FocusedPane::Changes)
        {
            return;
        }
        let search = self.file_filter_input.read(cx).value().to_string();
        let filters = self.settings.file_filters.clone();
        let auto_scope = self.settings.diff_scope_automatic;
        let endpoints = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let root = tab.repo.root().to_path_buf();
            let (files, _) = tab.get_filtered_files(&filters, &search);
            if files.is_empty() {
                return;
            }
            let all: Vec<String> = files.iter().map(|f| f.path.clone()).collect();
            let first = all.first().cloned().unwrap_or_default();
            let last = all.last().cloned().unwrap_or_default();
            tab.selected_files = all;
            if auto_scope {
                tab.diff_scope = DiffScope::WorkingTreeVsIndex;
            }
            (root, first, last)
        };
        self.file_selection_anchor = Some((endpoints.0.clone(), endpoints.1));
        self.file_selection_cursor = Some((endpoints.0, endpoints.2));
        self.reload_active_diff_async(cx);
        cx.notify();
    }
}
