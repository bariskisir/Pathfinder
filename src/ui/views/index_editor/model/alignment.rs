use super::*;

fn blocks(clusters: &[SideCluster]) -> Vec<IeTransferBlock> {
    clusters
        .iter()
        .map(|c| IeTransferBlock {
            index_start: c.index_start,
            index_end: c.index_end,
            replacement_lines: c.replacement_lines.clone(),
            first_row: usize::MAX,
            row_count: 0,
            kind: c.kind,
        })
        .collect()
}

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

    let parse_limit = if max_lines == 0 { 0 } else { max_lines.max(20_000) };
    let left_diffs = diff_texts_in_memory(path, &head, &index, 100_000, word_level, parse_limit);
    let right_diffs = diff_texts_in_memory(path, &index, &worktree, 100_000, word_level, parse_limit);
    let left_clusters = extract_clusters(left_diffs.first(), true);
    let right_clusters = extract_clusters(right_diffs.first(), false);

    let mut left_blocks = blocks(&left_clusters);
    let mut right_blocks = blocks(&right_clusters);
    let mut rows = Vec::new();
    let mut max_line_chars = 0usize;
    let mut l_gap_done = vec![false; left_clusters.len()];
    let mut r_gap_done = vec![false; right_clusters.len()];

    let mut i = 0usize;
    while i <= index_lines.len() {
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
            let h_list = l_gap_idx.map(|li| left_clusters[li].other_lines.as_slice()).unwrap_or(&[]);
            let w_list = r_gap_idx.map(|ri| right_clusters[ri].other_lines.as_slice()).unwrap_or(&[]);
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

        let starts_left = left_clusters.iter().any(|c| c.index_start == i && c.index_end > i);
        let starts_right = right_clusters.iter().any(|c| c.index_start == i && c.index_end > i);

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
                if c.index_start >= i && c.index_end <= span_end && (c.index_end > i || c.index_start > i) {
                    left_blocks[bi].first_row = first_row;
                    left_blocks[bi].row_count = row_cnt;
                }
            }
            for (bi, c) in right_clusters.iter().enumerate() {
                if c.index_start >= i && c.index_end <= span_end && (c.index_end > i || c.index_start > i) {
                    right_blocks[bi].first_row = first_row;
                    right_blocks[bi].row_count = row_cnt;
                }
            }

            let active_lb = left_clusters
                .iter()
                .position(|c| c.index_start >= i && c.index_end <= span_end && c.index_end > c.index_start);
            let active_rb = right_clusters
                .iter()
                .position(|c| c.index_start >= i && c.index_end <= span_end && c.index_end > c.index_start);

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
                                c.other_lines.iter().find(|(ln, _)| *ln == hn).map(|(_, s)| (c.kind, s.clone()))
                            })
                            .unwrap_or((IeChangeKind::Context, Vec::new()));
                        IeCell { line_no: (hn + 1) as u32, text: txt.clone(), kind, inline_spans: spans }
                    })
                });
                let idx_cell = (k < i_len).then_some(i + k).and_then(|in_| {
                    index_lines.get(in_).map(|txt| {
                        max_line_chars = max_line_chars.max(txt.chars().count());
                        let l_hit = left_clusters.iter().find(|c| in_ >= c.index_start && in_ < c.index_end);
                        let r_hit = right_clusters.iter().find(|c| in_ >= c.index_start && in_ < c.index_end);
                        let kind = l_hit
                            .map(|c| c.kind)
                            .or_else(|| r_hit.map(|c| c.kind))
                            .unwrap_or(IeChangeKind::Context);
                        let spans = l_hit
                            .and_then(|c| c.index_spans.get(&in_))
                            .or_else(|| r_hit.and_then(|c| c.index_spans.get(&in_)))
                            .cloned()
                            .unwrap_or_default();
                        IeCell { line_no: (in_ + 1) as u32, text: txt.clone(), kind, inline_spans: spans }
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
                                c.other_lines.iter().find(|(ln, _)| *ln == wn).map(|(_, s)| (c.kind, s.clone()))
                            })
                            .unwrap_or((IeChangeKind::Context, Vec::new()));
                        IeCell { line_no: (wn + 1) as u32, text: txt.clone(), kind, inline_spans: spans }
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

        let hn = find_synced_other_pos(&left_clusters, i);
        let wn = find_synced_other_pos(&right_clusters, i);
        let h_txt = head_lines.get(hn).cloned().unwrap_or_default();
        let i_txt = index_lines[i].clone();
        let w_txt = wt_lines.get(wn).cloned().unwrap_or_default();
        max_line_chars =
            max_line_chars.max(h_txt.chars().count()).max(i_txt.chars().count()).max(w_txt.chars().count());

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

    let changes = navigation::mark_changes(&mut rows);
    IndexEditorDoc { rows, left_blocks, right_blocks, changes, max_line_chars }
}
