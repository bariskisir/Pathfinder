use crate::state::{PathFinderApp, RepoTabState};
use gpui_kit::Context;
use std::rc::Rc;

pub(super) fn ordered_commit_hashes(tab: &RepoTabState, from_journal: bool) -> Vec<String> {
    if from_journal {
        tab.journal.iter().map(|r| r.commit.hash.clone()).collect()
    } else {
        tab.log_graph
            .iter()
            .map(|r| r.commit.hash.clone())
            .collect()
    }
}

impl PathFinderApp {
    /// Replaces commit selection with a single commit and loads its details.
    pub fn select_commit_single(&mut self, hash: String, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.selected_commit_hashes = vec![hash.clone()];
            tab.commit_selection_anchor = Some(hash.clone());
        }
        self.select_commit_async(hash, cx);
    }

    /// Toggles `hash` inside the active tab's multi-commit selection (`Ctrl`/`Cmd` + Click).
    pub fn select_commit_toggle(&mut self, hash: String, cx: &mut Context<Self>) {
        let next_active = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            if tab.selected_commit_hashes.is_empty()
                && let Some(cur) = tab.selected_commit_hash.clone()
            {
                tab.selected_commit_hashes.push(cur);
            }
            if let Some(pos) = tab.selected_commit_hashes.iter().position(|h| h == &hash) {
                tab.selected_commit_hashes.remove(pos);
                if tab.selected_commit_hashes.is_empty() {
                    tab.selected_commit_hash = None;
                    tab.loading_commit_hash = None;
                    tab.commit_selection_anchor = None;
                    tab.selected_commit_files = Rc::new(Vec::new());
                    tab.selected_commit_diffs = Rc::new(Vec::new());
                    tab.selected_commit_sig = None;
                    tab.selected_commit_note = None;
                    None
                } else if tab.selected_commit_hash.as_deref() == Some(hash.as_str()) {
                    tab.selected_commit_hashes.last().cloned()
                } else {
                    None
                }
            } else {
                tab.selected_commit_hashes.push(hash.clone());
                tab.commit_selection_anchor = Some(hash.clone());
                Some(hash)
            }
        };
        if let Some(active) = next_active {
            self.select_commit_async(active, cx);
        } else {
            cx.notify();
        }
    }

    /// Selects a contiguous commit range from the current anchor to `target_hash`
    /// (`Shift` + Click, or `Ctrl`/`Cmd` + `Shift` + Click when `additive` is true).
    pub fn select_commit_range(
        &mut self,
        target_hash: String,
        from_journal: bool,
        additive: bool,
        cx: &mut Context<Self>,
    ) {
        let found = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let ordered = ordered_commit_hashes(tab, from_journal);
            let Some(target_idx) = ordered.iter().position(|h| h == &target_hash) else {
                return self.select_commit_single(target_hash, cx);
            };
            let anchor_idx = tab
                .commit_selection_anchor
                .as_deref()
                .or(tab.selected_commit_hash.as_deref())
                .and_then(|a| ordered.iter().position(|h| h == a))
                .unwrap_or(target_idx);
            let (lo, hi) = (anchor_idx.min(target_idx), anchor_idx.max(target_idx));
            if additive {
                for h in &ordered[lo..=hi] {
                    if !tab.selected_commit_hashes.iter().any(|s| s == h) {
                        tab.selected_commit_hashes.push(h.clone());
                    }
                }
            } else {
                tab.selected_commit_hashes = ordered[lo..=hi].to_vec();
            }
            if tab.commit_selection_anchor.is_none() {
                tab.commit_selection_anchor = ordered.get(anchor_idx).cloned();
            }
            true
        };
        if found {
            self.select_commit_async(target_hash, cx);
        }
    }
}
