use crate::ui::views::overview_ruler::OverviewRulerModel;
use pathfinder_git::{
    BlameLine, CommitEntry, ConflictDocument, DiffScope, FileDiff, GrepMatch, RebaseTodoItem,
    ReflogEntry,
};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlameHighlightMode {
    #[default]
    Off,
    Commit,
    ChangesSince,
}

#[derive(Debug, Clone)]
pub enum ActiveSpecialView {
    None,
    FileCompare {
        path: String,
        left_label: String,
        right_label: String,
        left_content: String,
        right_content: String,
        diffs: Vec<FileDiff>,
        scope: DiffScope,
        current_change_idx: usize,
        compact: bool,
        word_wrap: bool,
        editing_right: bool,
        editor_synced: bool,
        overview_ruler: Rc<OverviewRulerModel>,
    },
    ConflictSolver(ConflictDocument),
    IndexEditor {
        path: String,
        head: Option<String>,
        index: Option<String>,
        worktree: Option<String>,
    },
    Blame {
        path: String,
        revision: Option<String>,
        lines: Rc<Vec<BlameLine>>,
        selected_line: Option<usize>,
        tracked_files: Rc<Vec<String>>,
        file_commits: Rc<Vec<CommitEntry>>,
    },
    FileHistory {
        path: String,
        commits: Vec<CommitEntry>,
        selected_idx: Option<usize>,
        selected_diffs: Vec<FileDiff>,
    },
    GrepSearch {
        query: String,
        case_insensitive: bool,
        use_regex: bool,
        matches: Vec<GrepMatch>,
    },
    InteractiveRebase {
        base_ref: String,
        items: Vec<RebaseTodoItem>,
        selected_idx: Option<usize>,
    },
    Reflog {
        entries: Vec<ReflogEntry>,
        selected_idx: Option<usize>,
    },
    CompareDiff {
        base_ref: String,
        target_ref: String,
        diffs: Vec<FileDiff>,
        selected_file_idx: usize,
    },
}
