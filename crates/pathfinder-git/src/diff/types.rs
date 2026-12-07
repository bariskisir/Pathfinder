use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffScope {
    WorkingTreeVsIndex,
    IndexVsHead,
    WorkingTreeVsHead,
    Commit(String),
    Range { base: String, target: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffOptions {
    pub context_lines: u32,
    pub ignore_whitespace: bool,
    #[serde(default)]
    pub ignore_case: bool,
    #[serde(default)]
    pub ignore_eol: bool,
    pub word_level: bool,
    /// Maximum number of diff lines parsed per file (`0` = unlimited).
    /// Protects UI memory and CPU when inspecting generated lockfiles or minified bundles.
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
    /// True when the source line in Git diff output ended with `\r\n` (CRLF).
    /// Preserved so partial hunk/line patches apply cleanly on CRLF files.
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
}

impl FileDiff {
    pub fn display_path(&self) -> &str {
        if !self.new_path.is_empty() && self.new_path != "/dev/null" {
            &self.new_path
        } else {
            &self.old_path
        }
    }
}

/// Row structure for Side-by-Side (Split) diff rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDiffRow {
    pub hunk_index: usize,
    pub hunk_header: Option<String>,
    pub left: Option<DiffLine>,
    pub right: Option<DiffLine>,
    pub left_line_idx: Option<usize>,
    pub right_line_idx: Option<usize>,
}
