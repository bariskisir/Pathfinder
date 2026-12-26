use super::resolve_next_index;
use super::views::key_to_nav_delta;
use crate::state::{ActiveModal, PathFinderApp};
use crate::ui::dialogs::quick_find::{filtered_object_hits, filtered_palette_commands};
use gpui_kit::{Context, ScrollStrategy, Window};

impl PathFinderApp {
    pub(crate) fn navigate_quick_find(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !matches!(self.modal, ActiveModal::CommandPalette | ActiveModal::FindObject { .. }) {
            return false;
        }
        if matches!(key, "enter" | "return") {
            return self.activate_quick_find_selection(window, cx);
        }
        let Some(delta) = key_to_nav_delta(key) else {
            return false;
        };
        let len = match &self.modal {
            ActiveModal::CommandPalette => filtered_palette_commands(self, cx).len(),
            ActiveModal::FindObject { tracked_files } => filtered_object_hits(self, tracked_files, cx).len(),
            _ => 0,
        };
        if len == 0 {
            return true;
        }
        let cur = self.quick_find_selected_idx.min(len - 1);
        let next = resolve_next_index(Some(cur), len, delta);
        self.quick_find_selected_idx = next;
        self.quick_find_scroll.scroll_to_item(next, ScrollStrategy::Nearest);
        cx.notify();
        true
    }

    pub(crate) fn activate_quick_find_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.modal.clone() {
            ActiveModal::CommandPalette => {
                let cmds = filtered_palette_commands(self, cx);
                if cmds.is_empty() {
                    return true;
                }
                let idx = self.quick_find_selected_idx.min(cmds.len() - 1);
                let run = cmds.into_iter().nth(idx).map(|c| c.run);
                self.modal = ActiveModal::None;
                if let Some(run) = run {
                    run(self, window, cx);
                } else {
                    cx.notify();
                }
                true
            }
            ActiveModal::FindObject { tracked_files } => {
                let hits = filtered_object_hits(self, &tracked_files, cx);
                if hits.is_empty() {
                    return true;
                }
                let idx = self.quick_find_selected_idx.min(hits.len() - 1);
                if let Some(hit) = hits.into_iter().nth(idx) {
                    self.open_object_target(hit.kind, hit.value, cx);
                }
                true
            }
            _ => false,
        }
    }
}
