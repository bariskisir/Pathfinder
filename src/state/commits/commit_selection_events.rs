use super::commit_selection::ordered_commit_hashes;
use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp, RightLowerTab};
use gpui_kit::{ClickEvent, Context, Pixels, Point, ScrollStrategy, Window};

impl PathFinderApp {
    pub fn handle_commit_row_click(
        &mut self,
        hash: String,
        pane: FocusedPane,
        evt: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_pane(pane, window, cx);
        if pane == FocusedPane::WorkflowGraph
            && let Some(t) = self.active_tab_mut()
        {
            t.workflow_show_working_tree = false;
        }
        let mods = evt.modifiers();
        let (shift, ctrl) = (mods.shift, mods.control || mods.platform);
        if evt.click_count() >= 2 && !shift && !ctrl {
            self.inspect_commit_popup(hash, cx);
        } else if shift {
            self.select_commit_range(hash, pane == FocusedPane::Journal, ctrl, cx);
        } else if ctrl {
            self.select_commit_toggle(hash, cx);
        } else {
            self.select_commit_single(hash, cx);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn handle_commit_row_right_click(
        &mut self,
        hash: String,
        short_hash: String,
        subject: String,
        pane: FocusedPane,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_pane(pane, window, cx);
        if pane == FocusedPane::WorkflowGraph
            && let Some(t) = self.active_tab_mut()
        {
            t.workflow_show_working_tree = false;
        }
        if !self.active_tab().is_some_and(|t| t.is_commit_selected(&hash)) {
            self.select_commit_single(hash.clone(), cx);
        }
        self.open_context_menu(ContextMenuTarget::Commit { hash, short_hash, subject }, position, cx);
    }

    pub(in crate::state) fn extend_commit_selection(
        &mut self,
        pane: FocusedPane,
        delta: isize,
        cx: &mut Context<Self>,
    ) {
        let from_journal = pane == FocusedPane::Journal;
        let next_hash = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            if from_journal && tab.right_lower_tab != RightLowerTab::Journal {
                return;
            }
            let ordered = ordered_commit_hashes(tab, from_journal);
            if ordered.is_empty() {
                return;
            }
            let cur_idx = tab.selected_commit_hash.as_deref().and_then(|h| ordered.iter().position(|x| x == h));
            let (anchor_idx, next_idx) = match cur_idx {
                Some(cur) => {
                    let anchor = tab
                        .commit_selection_anchor
                        .as_deref()
                        .and_then(|a| ordered.iter().position(|x| x == a))
                        .unwrap_or(cur);
                    let next = (cur as i64 + delta as i64).clamp(0, (ordered.len() - 1) as i64) as usize;
                    (anchor, next)
                }
                None => {
                    let start = if delta < 0 { ordered.len() - 1 } else { 0 };
                    (start, start)
                }
            };
            let (lo, hi) = (anchor_idx.min(next_idx), anchor_idx.max(next_idx));
            let next_selection = ordered[lo..=hi].to_vec();
            if pane == FocusedPane::WorkflowGraph {
                tab.workflow_show_working_tree = false;
                tab.workflow_graph_scroll_handle.scroll_to_item(next_idx + 1, ScrollStrategy::Nearest);
            } else if from_journal {
                tab.journal_scroll_handle.scroll_to_item(next_idx, ScrollStrategy::Nearest);
            } else {
                tab.log_scroll_handle.scroll_to_item(next_idx, ScrollStrategy::Nearest);
            }
            if cur_idx == Some(next_idx) && tab.selected_commit_hashes == next_selection {
                None
            } else {
                tab.selected_commit_hashes = next_selection;
                tab.commit_selection_anchor = ordered.get(anchor_idx).cloned();
                Some(ordered[next_idx].clone())
            }
        };
        let Some(next_hash) = next_hash else {
            cx.notify();
            return;
        };
        self.select_commit_async(next_hash, cx);
    }
}
