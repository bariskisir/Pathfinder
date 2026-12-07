use super::{
    CommitDetailSnapshot, JOURNAL_ROW_HEIGHT, LOG_ROW_HEIGHT, RepoTabState, WORKFLOW_ROW_HEIGHT,
    WORKFLOW_WT_ROW_HEIGHT,
};
use crate::state::types::ActiveSpecialView;
use gpui_kit::{px, size};
use pathfinder_core::Perspective;
use pathfinder_git::{CommitEntry, GraphRow};
use std::rc::Rc;

impl RepoTabState {
    /// Releases heavy memory buffers belonging to perspectives other than `next`,
    /// ensuring inactive views never linger in memory or slow down refreshes.
    pub fn release_inactive_perspective_data(&mut self, next: Perspective) {
        self.special_view = ActiveSpecialView::None;
        match next {
            Perspective::WorkingTree | Perspective::Review => {
                self.log_commits.clear();
                self.log_commits.shrink_to_fit();
                self.log_graph.clear();
                self.log_graph.shrink_to_fit();
                self.log_page_offset = 0;
                self.log_loaded = false;
                self.log_has_more = false;
                self.log_loading_more = false;
                self.log_total_count = None;
                self.loading_commit_hash = None;
                self.selected_commit_files = Rc::new(Vec::new());
                self.selected_commit_diffs = Rc::new(Vec::new());
                self.selected_commit_sig = None;
                self.selected_commit_note = None;
                self.reflog_entries = Rc::new(Vec::new());
                self.rebuild_virtual_sizes();
            }
            Perspective::LogGraph => {
                self.current_diffs = Rc::new(Vec::new());
                self.current_file_eol = None;
                self.previewing_stash = None;
                self.reflog_entries = Rc::new(Vec::new());
                self.log_commits.clear();
                self.log_graph.clear();
                self.log_page_offset = 0;
                self.log_loaded = false;
                self.log_has_more = false;
                self.log_loading_more = false;
                self.log_total_count = None;
                self.rebuild_virtual_sizes();
            }
            Perspective::Workflow => {
                self.reflog_entries = Rc::new(Vec::new());
                self.log_commits.clear();
                self.log_graph.clear();
                self.log_page_offset = 0;
                self.log_loaded = false;
                self.log_has_more = false;
                self.log_loading_more = false;
                self.log_total_count = None;
                self.rebuild_virtual_sizes();
            }
        }
    }

    /// Releases all heavy buffers when a repository tab becomes inactive in the background.
    pub fn release_background_tab_buffers(&mut self) {
        self.log_commits.clear();
        self.log_commits.shrink_to_fit();
        self.log_graph.clear();
        self.log_graph.shrink_to_fit();
        self.log_page_offset = 0;
        self.log_loaded = false;
        self.log_has_more = false;
        self.log_loading_more = false;
        self.current_diffs = Rc::new(Vec::new());
        self.loading_commit_hash = None;
        self.selected_commit_files = Rc::new(Vec::new());
        self.selected_commit_diffs = Rc::new(Vec::new());
        self.reflog_entries = Rc::new(Vec::new());
        self.rebuild_virtual_sizes();
    }

    /// Replaces the active commit log page with a bounded slice (`<= LOG_PAGE_SIZE` = 100 commits).
    pub fn set_log_page(
        &mut self,
        offset: usize,
        commits: Vec<CommitEntry>,
        graph: Vec<GraphRow>,
        has_more: bool,
    ) {
        self.log_page_offset = offset;
        self.log_commits = commits;
        self.log_graph = graph;
        self.log_has_more = has_more;
        self.log_loaded = true;
        self.log_loading_more = false;
        self.rebuild_virtual_sizes();
    }

    pub fn set_log_data(
        &mut self,
        commits: Vec<CommitEntry>,
        graph: Vec<GraphRow>,
        has_more: bool,
        total_count: Option<usize>,
    ) {
        self.log_commits = commits;
        self.log_graph = graph;
        self.log_has_more = has_more;
        self.log_total_count = total_count;
        self.log_loaded = true;
        self.rebuild_virtual_sizes();
    }

    pub fn rebuild_virtual_sizes(&mut self) {
        let len = self.log_graph.len();
        self.log_row_sizes = Rc::new(vec![size(px(0.0), px(LOG_ROW_HEIGHT)); len]);

        let mut wf_sizes = Vec::with_capacity(len + 1);
        wf_sizes.push(size(px(0.0), px(WORKFLOW_WT_ROW_HEIGHT)));
        wf_sizes.resize(len + 1, size(px(0.0), px(WORKFLOW_ROW_HEIGHT)));
        self.workflow_graph_row_sizes = Rc::new(wf_sizes);

        self.journal_row_sizes = Rc::new(vec![
            size(px(0.0), px(JOURNAL_ROW_HEIGHT));
            self.journal.len()
        ]);
    }

    /// Appends a newly loaded Journal page (deduplicating by commit hash) and refreshes virtual sizes.
    pub fn append_journal_page(&mut self, rows: Vec<GraphRow>, has_more: bool) {
        let mut combined = (*self.journal).clone();
        for row in rows {
            if !combined.iter().any(|r| r.commit.hash == row.commit.hash) {
                combined.push(row);
            }
        }
        self.journal_row_sizes =
            Rc::new(vec![size(px(0.0), px(JOURNAL_ROW_HEIGHT)); combined.len()]);
        self.journal = Rc::new(combined);
        self.journal_has_more = has_more;
        self.journal_loading_more = false;
    }

    pub fn is_commit_selected(&self, hash: &str) -> bool {
        self.selected_commit_hashes.iter().any(|h| h == hash)
            || self.selected_commit_hash.as_deref() == Some(hash)
    }

    pub fn apply_commit_detail(&mut self, detail: CommitDetailSnapshot) {
        self.selected_commit_hash = Some(detail.hash);
        self.loading_commit_hash = None;
        self.selected_commit_file_idx = 0;
        self.selected_commit_sig = detail.sig;
        self.selected_commit_note = detail.note;
        self.selected_commit_files = Rc::new(detail.files);
        self.selected_commit_overview_ruler = Rc::new(
            crate::ui::views::overview_ruler::compute_diff_overview_ruler(detail.diffs.first()),
        );
        self.selected_commit_diffs = Rc::new(detail.diffs);
    }
}
