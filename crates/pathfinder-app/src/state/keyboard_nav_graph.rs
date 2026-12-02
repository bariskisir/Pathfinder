use super::keyboard_nav::resolve_next_index;
use crate::state::{PathFinderApp, RightLowerTab};
use gpui_kit::{Context, ScrollStrategy};

impl PathFinderApp {
    pub(super) fn move_selection_log_graph(&mut self, delta: isize, cx: &mut Context<Self>) {
        let action = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let len = tab.log_graph.len();
            if len == 0 {
                return;
            }
            let cur = tab
                .selected_commit_hash
                .as_deref()
                .and_then(|h| tab.log_graph.iter().position(|r| r.commit.hash == h));
            if cur == Some(len - 1) && delta > 0 && tab.log_has_more && !tab.log_loading_more {
                Err(true) // next page
            } else if cur == Some(0)
                && delta < 0
                && tab.log_page_offset > 0
                && !tab.log_loading_more
            {
                Err(false) // prev page
            } else {
                let next_idx = resolve_next_index(cur, len, delta);
                tab.log_scroll_handle
                    .scroll_to_item(next_idx, ScrollStrategy::Nearest);
                Ok(tab.log_graph[next_idx].commit.hash.clone())
            }
        };
        match action {
            Ok(hash) => self.select_commit_in_active_tab(hash, cx),
            Err(true) => self.load_next_log_page(cx),
            Err(false) => self.load_prev_log_page(cx),
        }
    }

    pub(super) fn move_selection_workflow_graph(&mut self, delta: isize, cx: &mut Context<Self>) {
        enum WfNav {
            WorkingTree,
            Commit(String),
            NextPage,
        }
        let nav = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let total = tab.log_graph.len() + 1;
            let cur = if tab.workflow_show_working_tree {
                Some(0usize)
            } else {
                tab.selected_commit_hash
                    .as_deref()
                    .and_then(|h| tab.log_graph.iter().position(|r| r.commit.hash == h))
                    .map(|i| i + 1)
            };
            if cur == Some(total - 1) && delta > 0 && tab.log_has_more && !tab.log_loading_more {
                WfNav::NextPage
            } else {
                let next_vis = match cur {
                    Some(i) => (i as i64 + delta as i64).clamp(0, (total - 1) as i64) as usize,
                    None => 0,
                };
                tab.workflow_graph_scroll_handle
                    .scroll_to_item(next_vis, ScrollStrategy::Nearest);
                if next_vis == 0 {
                    tab.workflow_show_working_tree = true;
                    WfNav::WorkingTree
                } else {
                    tab.workflow_show_working_tree = false;
                    WfNav::Commit(tab.log_graph[next_vis - 1].commit.hash.clone())
                }
            }
        };
        match nav {
            WfNav::WorkingTree => {
                self.reload_active_diff_async(cx);
                cx.notify();
            }
            WfNav::Commit(hash) => {
                self.select_commit_in_active_tab(hash, cx);
            }
            WfNav::NextPage => {
                self.load_next_log_page(cx);
            }
        }
    }

    pub(super) fn move_selection_journal(&mut self, delta: isize, cx: &mut Context<Self>) {
        enum JournalNav {
            Commit(String, bool),
            Stash(String),
            None,
        }
        let nav = {
            let Some(tab) = self.active_tab() else {
                return;
            };
            match tab.right_lower_tab {
                RightLowerTab::Journal => {
                    let len = tab.journal.len();
                    if len == 0 {
                        JournalNav::None
                    } else {
                        let cur = tab
                            .selected_commit_hash
                            .as_deref()
                            .and_then(|h| tab.journal.iter().position(|r| r.commit.hash == h));
                        let next_idx = resolve_next_index(cur, len, delta);
                        tab.journal_scroll_handle
                            .scroll_to_item(next_idx, ScrollStrategy::Nearest);
                        let should_load_more = next_idx + 6 >= len
                            && tab.journal_has_more
                            && !tab.journal_loading_more;
                        JournalNav::Commit(
                            tab.journal[next_idx].commit.hash.clone(),
                            should_load_more,
                        )
                    }
                }
                RightLowerTab::Stashes => {
                    let len = tab.stashes.len();
                    if len == 0 {
                        JournalNav::None
                    } else {
                        let cur = tab
                            .previewing_stash
                            .as_deref()
                            .and_then(|sel| tab.stashes.iter().position(|st| st.selector == sel));
                        let next_idx = match cur {
                            Some(i) => {
                                (i as i64 + delta as i64).clamp(0, (len - 1) as i64) as usize
                            }
                            None => {
                                if delta < 0 {
                                    len - 1
                                } else {
                                    0
                                }
                            }
                        };
                        JournalNav::Stash(tab.stashes[next_idx].selector.clone())
                    }
                }
            }
        };
        match nav {
            JournalNav::Commit(hash, load_more) => {
                self.select_commit_in_active_tab(hash, cx);
                if load_more {
                    self.load_more_journal_commits(cx);
                }
            }
            JournalNav::Stash(sel) => self.preview_stash_diff(&sel, cx),
            JournalNav::None => {}
        }
    }
}
