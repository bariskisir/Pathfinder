use crate::git::{DiffLineKind, FileDiff, InlineHighlightSpan, diff_texts_in_memory};
use crate::ui::views::overview_ruler::{OverviewMarker, OverviewMarkerKind, OverviewRulerModel};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IeChangeKind {
    Context,
    Modified,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeCell {
    pub line_no: u32,
    pub text: String,
    pub kind: IeChangeKind,
    pub inline_spans: Vec<InlineHighlightSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeRow {
    pub head: Option<IeCell>,
    pub index: Option<IeCell>,
    pub worktree: Option<IeCell>,
    pub left_block: Option<usize>,
    pub right_block: Option<usize>,
    pub is_left_start: bool,
    pub is_left_end: bool,
    pub is_right_start: bool,
    pub is_right_end: bool,
    pub change_id: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeTransferBlock {
    pub index_start: usize,
    pub index_end: usize,
    pub replacement_lines: Vec<String>,
    pub first_row: usize,
    pub row_count: usize,
    pub kind: IeChangeKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeNavChange {
    pub first_row: usize,
    pub row_count: usize,
    pub index_line_1based: usize,
    pub left_block: Option<usize>,
    pub right_block: Option<usize>,
    pub kind: OverviewMarkerKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexEditorDoc {
    pub rows: Vec<IeRow>,
    pub left_blocks: Vec<IeTransferBlock>,
    pub right_blocks: Vec<IeTransferBlock>,
    pub changes: Vec<IeNavChange>,
    pub max_line_chars: usize,
}

#[derive(Debug, Clone)]
struct SideCluster {
    index_start: usize,
    index_end: usize,
    other_start: usize,
    other_end: usize,
    other_lines: Vec<(usize, Vec<InlineHighlightSpan>)>,
    index_spans: HashMap<usize, Vec<InlineHighlightSpan>>,
    kind: IeChangeKind,
    replacement_lines: Vec<String>,
}

fn normalize_lf(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn split_plain_lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.lines().map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect()
}

fn extract_clusters(diff: Option<&FileDiff>, index_is_new: bool) -> Vec<SideCluster> {
    let Some(fd) = diff else {
        return Vec::new();
    };
    let mut clusters = Vec::new();
    let mut idx_cursor = 0usize;
    let mut other_cursor = 0usize;

    for hunk in &fd.hunks {
        let mut active_idx_start: Option<usize> = None;
        let mut active_idx_end = idx_cursor;
        let mut active_other_start: Option<usize> = None;
        let mut active_other_end = other_cursor;
        let mut other_lines: Vec<(usize, Vec<InlineHighlightSpan>)> = Vec::new();
        let mut index_spans: HashMap<usize, Vec<InlineHighlightSpan>> = HashMap::new();
        let mut replacement_lines: Vec<String> = Vec::new();
        let mut saw_index = false;
        let mut saw_other = false;

        let flush = |clusters: &mut Vec<SideCluster>,
                     a_idx_s: &mut Option<usize>,
                     a_idx_e: &mut usize,
                     a_oth_s: &mut Option<usize>,
                     a_oth_e: &mut usize,
                     o_lines: &mut Vec<(usize, Vec<InlineHighlightSpan>)>,
                     i_spans: &mut HashMap<usize, Vec<InlineHighlightSpan>>,
                     repl: &mut Vec<String>,
                     s_idx: &mut bool,
                     s_oth: &mut bool| {
            if let Some(is) = a_idx_s.take() {
                let os = a_oth_s.take().unwrap_or(*a_oth_e);
                let kind = match (*s_idx, *s_oth) {
                    (true, true) => IeChangeKind::Modified,
                    (true, false) => {
                        if index_is_new {
                            IeChangeKind::Added
                        } else {
                            IeChangeKind::Removed
                        }
                    }
                    (false, true) => {
                        if index_is_new {
                            IeChangeKind::Removed
                        } else {
                            IeChangeKind::Added
                        }
                    }
                    (false, false) => IeChangeKind::Context,
                };
                clusters.push(SideCluster {
                    index_start: is,
                    index_end: (*a_idx_e).max(is),
                    other_start: os,
                    other_end: (*a_oth_e).max(os),
                    other_lines: std::mem::take(o_lines),
                    index_spans: std::mem::take(i_spans),
                    kind,
                    replacement_lines: std::mem::take(repl),
                });
            }
            *s_idx = false;
            *s_oth = false;
        };

        for line in &hunk.lines {
            match line.kind {
                DiffLineKind::Context => {
                    flush(
                        &mut clusters,
                        &mut active_idx_start,
                        &mut active_idx_end,
                        &mut active_other_start,
                        &mut active_other_end,
                        &mut other_lines,
                        &mut index_spans,
                        &mut replacement_lines,
                        &mut saw_index,
                        &mut saw_other,
                    );
                    let idx_n = if index_is_new { line.new_lineno } else { line.old_lineno };
                    let oth_n = if index_is_new { line.old_lineno } else { line.new_lineno };
                    if let Some(n) = idx_n {
                        idx_cursor = n as usize;
                    }
                    if let Some(n) = oth_n {
                        other_cursor = n as usize;
                    }
                    active_idx_end = idx_cursor;
                    active_other_end = other_cursor;
                }
                DiffLineKind::Deletion | DiffLineKind::Addition => {
                    active_idx_start.get_or_insert(idx_cursor);
                    active_other_start.get_or_insert(other_cursor);
                    let is_idx_line = (index_is_new && line.kind == DiffLineKind::Addition)
                        || (!index_is_new && line.kind == DiffLineKind::Deletion);
                    if is_idx_line {
                        let ln = if index_is_new { line.new_lineno } else { line.old_lineno };
                        let zero_i = ln.map(|n| n.saturating_sub(1) as usize).unwrap_or(idx_cursor);
                        idx_cursor = zero_i + 1;
                        active_idx_end = idx_cursor;
                        if !line.inline_spans.is_empty() {
                            index_spans.insert(zero_i, line.inline_spans.clone());
                        }
                        saw_index = true;
                    } else {
                        let ln = if index_is_new { line.old_lineno } else { line.new_lineno };
                        let zero_o = ln.map(|n| n.saturating_sub(1) as usize).unwrap_or(other_cursor);
                        other_cursor = zero_o + 1;
                        active_other_end = other_cursor;
                        other_lines.push((zero_o, line.inline_spans.clone()));
                        replacement_lines.push(line.content.clone());
                        saw_other = true;
                    }
                }
                DiffLineKind::NoNewline => {}
            }
        }

        flush(
            &mut clusters,
            &mut active_idx_start,
            &mut active_idx_end,
            &mut active_other_start,
            &mut active_other_end,
            &mut other_lines,
            &mut index_spans,
            &mut replacement_lines,
            &mut saw_index,
            &mut saw_other,
        );
    }

    clusters
}

fn find_synced_other_pos(clusters: &[SideCluster], idx_pos: usize) -> usize {
    let mut delta: isize = 0;
    for c in clusters {
        if c.index_end <= idx_pos {
            let oth_len = (c.other_end - c.other_start) as isize;
            let idx_len = (c.index_end - c.index_start) as isize;
            delta += oth_len - idx_len;
        }
    }
    ((idx_pos as isize) + delta).max(0) as usize
}

pub(crate) fn splice_index_lines(current_index: &str, start: usize, end: usize, replacement: &[String]) -> String {
    let eol = if current_index.contains("\r\n") { "\r\n" } else { "\n" };
    let had_trailing = current_index.ends_with('\n');
    let mut lines = split_plain_lines(current_index);
    let safe_start = start.min(lines.len());
    let safe_end = end.clamp(safe_start, lines.len());
    lines.splice(safe_start..safe_end, replacement.iter().cloned());
    if lines.is_empty() {
        return String::new();
    }
    let mut out = lines.join(eol);
    if had_trailing || !out.is_empty() {
        out.push_str(eol);
    }
    out
}

mod alignment;
mod navigation;
pub(crate) use alignment::build_index_editor_doc;
pub(crate) use navigation::compute_index_editor_ruler;
