use crate::ui::views::overview_ruler::{OverviewMarker, OverviewMarkerKind, OverviewRulerModel};
use pathfinder_git::{DiffLineKind, FileDiff, InlineHighlightSpan, diff_texts_in_memory};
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
    text.lines()
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect()
}

/// Extracts index-anchored change clusters from an in-memory `FileDiff`.
/// When `index_is_new` is true, the diff compares `HEAD` (`old`) -> `Index` (`new`).
/// When `index_is_new` is false, the diff compares `Index` (`old`) -> `Working Tree` (`new`).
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
                    let idx_n = if index_is_new {
                        line.new_lineno
                    } else {
                        line.old_lineno
                    };
                    let oth_n = if index_is_new {
                        line.old_lineno
                    } else {
                        line.new_lineno
                    };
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
                        let ln = if index_is_new {
                            line.new_lineno
                        } else {
                            line.old_lineno
                        };
                        let zero_i = ln
                            .map(|n| n.saturating_sub(1) as usize)
                            .unwrap_or(idx_cursor);
                        idx_cursor = zero_i + 1;
                        active_idx_end = idx_cursor;
                        if !line.inline_spans.is_empty() {
                            index_spans.insert(zero_i, line.inline_spans.clone());
                        }
                        saw_index = true;
                    } else {
                        let ln = if index_is_new {
                            line.old_lineno
                        } else {
                            line.new_lineno
                        };
                        let zero_o = ln
                            .map(|n| n.saturating_sub(1) as usize)
                            .unwrap_or(other_cursor);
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

/// Builds a synchronized 3-pane alignment document (`HEAD` | `Index` | `Working Tree`)
/// with word-level diff highlights and per-hunk transfer metadata.
pub(crate) fn build_index_editor_doc(
    path: &str,
    head: &str,
    index: &str,
    worktree: &str,
    word_level: bool,
    max_lines: usize,
) -> IndexEditorDoc {
    let head = normalize_lf(head);
    let index = normalize_lf(index);
    let worktree = normalize_lf(worktree);

    let head_lines = split_plain_lines(&head);
    let index_lines = split_plain_lines(&index);
    let wt_lines = split_plain_lines(&worktree);

    let parse_limit = if max_lines == 0 {
        0
    } else {
        max_lines.max(20_000)
    };
    let left_diffs = diff_texts_in_memory(path, &head, &index, 100_000, word_level, parse_limit);
    let right_diffs =
        diff_texts_in_memory(path, &index, &worktree, 100_000, word_level, parse_limit);
    let left_clusters = extract_clusters(left_diffs.first(), true);
    let right_clusters = extract_clusters(right_diffs.first(), false);

    let mut left_blocks: Vec<IeTransferBlock> = left_clusters
        .iter()
        .map(|c| IeTransferBlock {
            index_start: c.index_start,
            index_end: c.index_end,
            replacement_lines: c.replacement_lines.clone(),
            first_row: usize::MAX,
            row_count: 0,
            kind: c.kind,
        })
        .collect();
    let mut right_blocks: Vec<IeTransferBlock> = right_clusters
        .iter()
        .map(|c| IeTransferBlock {
            index_start: c.index_start,
            index_end: c.index_end,
            replacement_lines: c.replacement_lines.clone(),
            first_row: usize::MAX,
            row_count: 0,
            kind: c.kind,
        })
        .collect();

    let mut rows = Vec::new();
    let mut max_line_chars = 0usize;
    let mut l_gap_done = vec![false; left_clusters.len()];
    let mut r_gap_done = vec![false; right_clusters.len()];

    let mut i = 0usize;
    while i <= index_lines.len() {
        // 1. Check for pure gap clusters pinned cleanly at index slot `i` (`start == end == i`).
        let l_gap_idx = left_clusters
            .iter()
            .enumerate()
            .find(|(bi, c)| !l_gap_done[*bi] && c.index_start == i && c.index_end == i)
            .map(|(bi, _)| bi);
        let r_gap_idx = right_clusters
            .iter()
            .enumerate()
            .find(|(bi, c)| !r_gap_done[*bi] && c.index_start == i && c.index_end == i)
            .map(|(bi, _)| bi);

        if l_gap_idx.is_some() || r_gap_idx.is_some() {
            if let Some(li) = l_gap_idx {
                l_gap_done[li] = true;
            }
            if let Some(ri) = r_gap_idx {
                r_gap_done[ri] = true;
            }
            let h_list = l_gap_idx
                .map(|li| left_clusters[li].other_lines.as_slice())
                .unwrap_or(&[]);
            let w_list = r_gap_idx
                .map(|ri| right_clusters[ri].other_lines.as_slice())
                .unwrap_or(&[]);
            let count = h_list.len().max(w_list.len()).max(1);
            let first_row = rows.len();
            if let Some(li) = l_gap_idx {
                left_blocks[li].first_row = first_row;
                left_blocks[li].row_count = count;
            }
            if let Some(ri) = r_gap_idx {
                right_blocks[ri].first_row = first_row;
                right_blocks[ri].row_count = count;
            }
            for k in 0..count {
                let head_cell = h_list.get(k).and_then(|(ln, spans)| {
                    head_lines.get(*ln).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        IeCell {
                            line_no: (*ln + 1) as u32,
                            text: txt.clone(),
                            kind: IeChangeKind::Removed,
                            inline_spans: spans.clone(),
                        }
                    })
                });
                let wt_cell = w_list.get(k).and_then(|(ln, spans)| {
                    wt_lines.get(*ln).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        IeCell {
                            line_no: (*ln + 1) as u32,
                            text: txt.clone(),
                            kind: IeChangeKind::Added,
                            inline_spans: spans.clone(),
                        }
                    })
                });
                rows.push(IeRow {
                    head: head_cell,
                    index: None,
                    worktree: wt_cell,
                    left_block: l_gap_idx,
                    right_block: r_gap_idx,
                    is_left_start: l_gap_idx.is_some() && k == 0,
                    is_left_end: l_gap_idx.is_some() && k + 1 == count,
                    is_right_start: r_gap_idx.is_some() && k == 0,
                    is_right_end: r_gap_idx.is_some() && k + 1 == count,
                    change_id: None,
                });
            }
            continue;
        }

        if i == index_lines.len() {
            break;
        }

        // 2. Check if line `i` starts a non-empty change cluster on either side.
        let starts_left = left_clusters
            .iter()
            .any(|c| c.index_start == i && c.index_end > i);
        let starts_right = right_clusters
            .iter()
            .any(|c| c.index_start == i && c.index_end > i);

        if starts_left || starts_right {
            let mut span_end = i + 1;
            for c in left_clusters.iter().chain(right_clusters.iter()) {
                if c.index_start == i && c.index_end > span_end {
                    span_end = c.index_end;
                }
            }
            loop {
                let mut grown = false;
                for c in left_clusters.iter().chain(right_clusters.iter()) {
                    if c.index_start > i && c.index_start < span_end && c.index_end > span_end {
                        span_end = c.index_end;
                        grown = true;
                    }
                }
                if !grown {
                    break;
                }
            }
            // Also include any zero-width gap clusters strictly inside `(i..span_end)`.
            for (bi, c) in left_clusters.iter().enumerate() {
                if c.index_start > i && c.index_start < span_end && c.index_end == c.index_start {
                    l_gap_done[bi] = true;
                }
            }
            for (bi, c) in right_clusters.iter().enumerate() {
                if c.index_start > i && c.index_start < span_end && c.index_end == c.index_start {
                    r_gap_done[bi] = true;
                }
            }

            let h_start = find_synced_other_pos(&left_clusters, i);
            let h_end = find_synced_other_pos(&left_clusters, span_end);
            let w_start = find_synced_other_pos(&right_clusters, i);
            let w_end = find_synced_other_pos(&right_clusters, span_end);

            let h_len = h_end.saturating_sub(h_start);
            let i_len = span_end.saturating_sub(i);
            let w_len = w_end.saturating_sub(w_start);
            let row_cnt = h_len.max(i_len).max(w_len).max(1);
            let first_row = rows.len();

            for (bi, c) in left_clusters.iter().enumerate() {
                if c.index_start >= i
                    && c.index_end <= span_end
                    && (c.index_end > i || c.index_start > i)
                {
                    left_blocks[bi].first_row = first_row;
                    left_blocks[bi].row_count = row_cnt;
                }
            }
            for (bi, c) in right_clusters.iter().enumerate() {
                if c.index_start >= i
                    && c.index_end <= span_end
                    && (c.index_end > i || c.index_start > i)
                {
                    right_blocks[bi].first_row = first_row;
                    right_blocks[bi].row_count = row_cnt;
                }
            }

            let active_lb = left_clusters.iter().position(|c| {
                c.index_start >= i && c.index_end <= span_end && c.index_end > c.index_start
            });
            let active_rb = right_clusters.iter().position(|c| {
                c.index_start >= i && c.index_end <= span_end && c.index_end > c.index_start
            });

            for k in 0..row_cnt {
                let head_cell = (k < h_len).then_some(h_start + k).and_then(|hn| {
                    head_lines.get(hn).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        let (kind, spans) = left_clusters
                            .iter()
                            .enumerate()
                            .find(|(bi, _)| {
                                left_blocks[*bi].row_count > 0
                                    && hn >= left_clusters[*bi].other_start
                                    && hn < left_clusters[*bi].other_end
                            })
                            .and_then(|(_, c)| {
                                c.other_lines
                                    .iter()
                                    .find(|(ln, _)| *ln == hn)
                                    .map(|(_, s)| (c.kind, s.clone()))
                            })
                            .unwrap_or((IeChangeKind::Context, Vec::new()));
                        IeCell {
                            line_no: (hn + 1) as u32,
                            text: txt.clone(),
                            kind,
                            inline_spans: spans,
                        }
                    })
                });
                let idx_cell = (k < i_len).then_some(i + k).and_then(|in_| {
                    index_lines.get(in_).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        let l_hit = left_clusters
                            .iter()
                            .find(|c| in_ >= c.index_start && in_ < c.index_end);
                        let r_hit = right_clusters
                            .iter()
                            .find(|c| in_ >= c.index_start && in_ < c.index_end);
                        let kind = l_hit
                            .map(|c| c.kind)
                            .or_else(|| r_hit.map(|c| c.kind))
                            .unwrap_or(IeChangeKind::Context);
                        let spans = l_hit
                            .and_then(|c| c.index_spans.get(&in_))
                            .or_else(|| r_hit.and_then(|c| c.index_spans.get(&in_)))
                            .cloned()
                            .unwrap_or_default();
                        IeCell {
                            line_no: (in_ + 1) as u32,
                            text: txt.clone(),
                            kind,
                            inline_spans: spans,
                        }
                    })
                });
                let wt_cell = (k < w_len).then_some(w_start + k).and_then(|wn| {
                    wt_lines.get(wn).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        let (kind, spans) = right_clusters
                            .iter()
                            .enumerate()
                            .find(|(bi, _)| {
                                right_blocks[*bi].row_count > 0
                                    && wn >= right_clusters[*bi].other_start
                                    && wn < right_clusters[*bi].other_end
                            })
                            .and_then(|(_, c)| {
                                c.other_lines
                                    .iter()
                                    .find(|(ln, _)| *ln == wn)
                                    .map(|(_, s)| (c.kind, s.clone()))
                            })
                            .unwrap_or((IeChangeKind::Context, Vec::new()));
                        IeCell {
                            line_no: (wn + 1) as u32,
                            text: txt.clone(),
                            kind,
                            inline_spans: spans,
                        }
                    })
                });

                rows.push(IeRow {
                    head: head_cell,
                    index: idx_cell,
                    worktree: wt_cell,
                    left_block: active_lb,
                    right_block: active_rb,
                    is_left_start: active_lb.is_some() && k == 0,
                    is_left_end: active_lb.is_some() && k + 1 == row_cnt,
                    is_right_start: active_rb.is_some() && k == 0,
                    is_right_end: active_rb.is_some() && k + 1 == row_cnt,
                    change_id: None,
                });
            }
            i = span_end;
            continue;
        }

        // 3. Synchronized unchanged context row across all 3 panes.
        let hn = find_synced_other_pos(&left_clusters, i);
        let wn = find_synced_other_pos(&right_clusters, i);
        let h_txt = head_lines.get(hn).cloned().unwrap_or_default();
        let i_txt = index_lines[i].clone();
        let w_txt = wt_lines.get(wn).cloned().unwrap_or_default();
        max_line_chars = max_line_chars
            .max(h_txt.chars().count())
            .max(i_txt.chars().count())
            .max(w_txt.chars().count());

        rows.push(IeRow {
            head: head_lines.get(hn).map(|_| IeCell {
                line_no: (hn + 1) as u32,
                text: h_txt,
                kind: IeChangeKind::Context,
                inline_spans: Vec::new(),
            }),
            index: Some(IeCell {
                line_no: (i + 1) as u32,
                text: i_txt,
                kind: IeChangeKind::Context,
                inline_spans: Vec::new(),
            }),
            worktree: wt_lines.get(wn).map(|_| IeCell {
                line_no: (wn + 1) as u32,
                text: w_txt,
                kind: IeChangeKind::Context,
                inline_spans: Vec::new(),
            }),
            left_block: None,
            right_block: None,
            is_left_start: false,
            is_left_end: false,
            is_right_start: false,
            is_right_end: false,
            change_id: None,
        });
        i += 1;
    }

    // Group contiguous changed rows into navigable `changes` and stamp `change_id`.
    let mut changes = Vec::new();
    let mut row_idx = 0usize;
    while row_idx < rows.len() {
        if rows[row_idx].left_block.is_none() && rows[row_idx].right_block.is_none() {
            row_idx += 1;
            continue;
        }
        let start = row_idx;
        let mut lb = rows[row_idx].left_block;
        let mut rb = rows[row_idx].right_block;
        let mut idx_lno = rows[row_idx].index.as_ref().map(|c| c.line_no as usize);
        let mut has_mod = false;
        let mut has_add = false;
        let mut has_rem = false;
        while row_idx < rows.len()
            && (rows[row_idx].left_block.is_some() || rows[row_idx].right_block.is_some())
        {
            let r = &rows[row_idx];
            lb = lb.or(r.left_block);
            rb = rb.or(r.right_block);
            idx_lno = idx_lno.or_else(|| r.index.as_ref().map(|c| c.line_no as usize));
            for c in [r.head.as_ref(), r.index.as_ref(), r.worktree.as_ref()]
                .into_iter()
                .flatten()
            {
                match c.kind {
                    IeChangeKind::Modified => has_mod = true,
                    IeChangeKind::Added => has_add = true,
                    IeChangeKind::Removed => has_rem = true,
                    IeChangeKind::Context => {}
                }
            }
            row_idx += 1;
        }
        let cid = changes.len();
        for row in &mut rows[start..row_idx] {
            row.change_id = Some(cid);
        }
        let marker_kind = if has_mod || (has_add && has_rem) {
            OverviewMarkerKind::Modified
        } else if has_add {
            OverviewMarkerKind::Added
        } else {
            OverviewMarkerKind::Removed
        };
        changes.push(IeNavChange {
            first_row: start,
            row_count: row_idx - start,
            index_line_1based: idx_lno.unwrap_or(1).max(1),
            left_block: lb,
            right_block: rb,
            kind: marker_kind,
        });
    }

    IndexEditorDoc {
        rows,
        left_blocks,
        right_blocks,
        changes,
        max_line_chars,
    }
}

pub(crate) fn compute_index_editor_ruler(doc: &IndexEditorDoc) -> OverviewRulerModel {
    let total = doc.rows.len();
    if total == 0 || doc.changes.is_empty() {
        return OverviewRulerModel::default();
    }
    let total_f = total as f32;
    let markers = doc
        .changes
        .iter()
        .enumerate()
        .map(|(change_idx, ch)| OverviewMarker {
            start_frac: (ch.first_row as f32 / total_f).clamp(0.0, 0.985),
            span_frac: ((ch.row_count as f32) / total_f).max(0.008),
            target_row: ch.first_row,
            change_idx,
            kind: ch.kind,
        })
        .collect();
    OverviewRulerModel {
        total_rows: total,
        markers,
    }
}

/// Replaces `lines[start..end]` in `current_index` with `replacement` while preserving EOL style.
pub(crate) fn splice_index_lines(
    current_index: &str,
    start: usize,
    end: usize,
    replacement: &[String],
) -> String {
    let eol = if current_index.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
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
