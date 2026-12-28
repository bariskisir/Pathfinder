mod history;
mod picker;
mod submit;

pub use picker::RevisionPicker;
pub use submit::IntegrationAction;

use super::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, ScrollStrategy, Window};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Integration {
    Merge,
    Rebase,
    Reset,
    ResetAdvanced,
    Checkout,
    CherryPick,
    Revert,
}

impl PathFinderApp {
    pub fn shortcut_open_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_selected_integration(Integration::Merge, window, cx);
    }

    pub fn shortcut_open_rebase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_selected_integration(Integration::Rebase, window, cx);
    }

    fn open_selected_integration(&mut self, operation: Integration, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.is_commit_focus_context() {
            self.selected_commit_summary().map(|commit| commit.hash)
        } else {
            self.active_tab().and_then(|tab| tab.selected_branch.clone())
        };
        self.open_integration(operation, target.as_deref().unwrap_or_default(), window, cx);
    }

    pub fn open_integration(
        &mut self,
        operation: Integration,
        reference: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab() else { return };
        let picker =
            RevisionPicker::new(operation, tab.repo.root().to_owned(), tab.status.branch.oid.clone(), reference);
        self.dismiss_popups();
        self.revision_filter.update(cx, |input, cx| input.set_value("", window, cx));
        self.revision_scroll = gpui_kit::component::VirtualListScrollHandle::new();
        self.modal = ActiveModal::Integration(Box::new(picker));
        self.load_revisions(cx);
    }

    pub(crate) fn select_commit_target(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ActiveModal::Integration(picker) = &self.modal else { return };
        if !picker.can_submit() || !self.active_tab().is_some_and(|tab| tab.repo.root() == picker.root) {
            return;
        }
        let Some(row) = picker.selection.and_then(|idx| picker.row(idx)) else { return };
        let c = &row.commit;
        match picker.operation {
            Integration::Checkout => {
                let hash = c.hash.clone();
                self.open_modal(ActiveModal::CheckoutRef, &[&hash], window, cx);
            }
            Integration::ResetAdvanced => {
                let target = c.hash.clone();
                self.open_modal(
                    ActiveModal::ResetToRef { target: target.clone(), mode: crate::git::ResetMode::Mixed },
                    &[&target],
                    window,
                    cx,
                );
            }
            Integration::Reset => self.confirm_reset_commit(c.hash.clone(), c.short_hash.clone(), cx),
            Integration::CherryPick | Integration::Revert => {
                self.request_ordered_transfer(
                    c.hash.clone(),
                    c.subject.clone(),
                    picker.selected_hashes(),
                    picker.operation == Integration::Revert,
                    cx,
                );
            }
            Integration::Merge | Integration::Rebase => {}
        }
    }

    pub(crate) fn filter_revisions(&mut self, cx: &mut Context<Self>) {
        let ActiveModal::Integration(picker) = &mut self.modal else { return };
        picker.filter(self.revision_filter.read(cx).value().trim());
        self.revision_scroll.scroll_to_item(picker.selection.unwrap_or_default(), ScrollStrategy::Nearest);
        cx.notify();
    }

    pub(crate) fn toggle_revision_regex(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::Integration(picker) = &mut self.modal {
            picker.regex = !picker.regex;
            self.filter_revisions(cx);
        }
    }

    pub(crate) fn toggle_branch_tips(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::Integration(picker) = &mut self.modal {
            picker.branches_only = !picker.branches_only;
            picker.limit = history::PAGE_SIZE;
            self.load_revisions(cx);
        }
    }

    pub(crate) fn select_revision(&mut self, index: usize, extend: bool, toggle: bool, cx: &mut Context<Self>) {
        if let ActiveModal::Integration(picker) = &mut self.modal
            && index < picker.visible.len()
        {
            picker.select(index, extend, toggle);
            self.revision_scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    pub(crate) fn navigate_revisions(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let ActiveModal::Integration(picker) = &self.modal else { return false };
        let len = picker.visible.len();
        if len == 0 {
            return matches!(key, "up" | "down" | "pageup" | "pagedown" | "home" | "end");
        }
        let current = picker.selection.unwrap_or(0).min(len - 1);
        let next = match key {
            "up" => current.saturating_sub(1),
            "down" => (current + 1).min(len - 1),
            "pageup" => current.saturating_sub(15),
            "pagedown" => (current + 15).min(len - 1),
            "home" => 0,
            "end" => len - 1,
            _ => return false,
        };
        self.select_revision(next, false, false, cx);
        true
    }
}
