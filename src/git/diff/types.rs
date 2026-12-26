use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffScope {
    WorkingTreeVsIndex,
    IndexVsHead,
    WorkingTreeVsHead,
    Commit(String),
    Range { base: String, target: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DiffOptions {
    pub context_lines: u32,
    pub ignore_whitespace: bool,
    #[serde(default)]
    pub ignore_case: bool,
    #[serde(default)]
    pub ignore_eol: bool,
    pub word_level: bool,

    pub max_lines: usize,
}

impl Default for DiffOptions {
    fn default() -> Self {
        Self {
            context_lines: 3,
            ignore_whitespace: false,
            ignore_case: false,
            ignore_eol: false,
            word_level: true,
            max_lines: 4_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineHighlightSpan {
    pub start: usize,
    pub end: usize,
    pub emphasized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffLineKind {
    Context,
    Addition,
    Deletion,
    NoNewline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_lineno: Option<u32>,
    pub new_lineno: Option<u32>,
    pub content: String,
    pub inline_spans: Vec<InlineHighlightSpan>,

    #[serde(default)]
    pub has_cr: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiff {
    pub old_path: String,
    pub new_path: String,
    pub is_binary: bool,
    pub is_new_file: bool,
    pub is_deleted_file: bool,
    pub is_renamed: bool,
    pub old_mode: Option<String>,
    pub new_mode: Option<String>,
    pub hunks: Vec<DiffHunk>,
    pub additions: usize,
    pub deletions: usize,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub total_lines: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_file_lines: Option<u32>,
}

impl FileDiff {
    pub fn display_path(&self) -> &str {
        if !self.new_path.is_empty() && self.new_path != "/dev/null" { &self.new_path } else { &self.old_path }
    }

    pub fn hidden_lines_before_hunk(&self, h_idx: usize) -> u32 {
        if self.is_binary || self.is_new_file || self.is_deleted_file {
            return 0;
        }
        let Some(hunk) = self.hunks.get(h_idx) else {
            return 0;
        };
        if h_idx == 0 {
            if hunk.old_start <= 1 || hunk.new_start <= 1 {
                return 0;
            }
            return hunk.new_start.saturating_sub(1).min(hunk.old_start.saturating_sub(1));
        }
        let prev = &self.hunks[h_idx - 1];
        let prev_old_end = prev.old_start.saturating_add(prev.old_lines);
        let prev_new_end = prev.new_start.saturating_add(prev.new_lines);
        hunk.new_start.saturating_sub(prev_new_end).min(hunk.old_start.saturating_sub(prev_old_end))
    }

    pub fn hidden_lines_after_last_hunk(&self) -> u32 {
        if self.is_binary || self.is_new_file || self.is_deleted_file || self.truncated {
            return 0;
        }
        let Some(last) = self.hunks.last() else {
            return 0;
        };
        let Some(total) = self.new_file_lines else {
            return 0;
        };
        let last_shown = last.new_start.saturating_add(last.new_lines).saturating_sub(1);
        total.saturating_sub(last_shown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDiffRow {
    pub hunk_index: usize,
    pub hunk_header: Option<String>,
    pub left: Option<DiffLine>,
    pub right: Option<DiffLine>,
    pub left_line_idx: Option<usize>,
    pub right_line_idx: Option<usize>,
}
