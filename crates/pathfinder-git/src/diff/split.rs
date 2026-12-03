use super::types::{DiffHunk, DiffLine, DiffLineKind, FileDiff, SplitDiffRow};

/// Builds synthetic `FileDiff` for an untracked text file so it previews cleanly in Changes View.
pub fn build_untracked_file_diff(rel_path: &str, content: &str) -> FileDiff {
    build_untracked_file_diff_limited(rel_path, content, 4_000)
}

/// Builds synthetic `FileDiff` for an untracked text file capped to `max_lines` (`0` = unlimited).
pub fn build_untracked_file_diff_limited(
    rel_path: &str,
    content: &str,
    max_lines: usize,
) -> FileDiff {
    let mut lines = Vec::new();
    let mut total_lines = 0usize;
    let mut truncated = false;
    let body = content.strip_suffix('\n').unwrap_or(content);
    let raw_lines: Vec<&str> = if content.is_empty() {
        Vec::new()
    } else {
        body.split('\n').collect()
    };
    for (idx, text) in raw_lines.into_iter().enumerate() {
        total_lines += 1;
        if max_lines > 0 && lines.len() >= max_lines {
            truncated = true;
            continue;
        }
        let (clean, has_cr) = match text.strip_suffix('\r') {
            Some(stripped) => (stripped, true),
            None => (text, false),
        };
        lines.push(DiffLine {
            kind: DiffLineKind::Addition,
            old_lineno: None,
            new_lineno: Some((idx + 1) as u32),
            content: clean.to_string(),
            inline_spans: Vec::new(),
            has_cr,
        });
    }
    let kept = lines.len();
    let hunks = if kept == 0 {
        Vec::new()
    } else {
        vec![DiffHunk {
            old_start: 0,
            old_lines: 0,
            new_start: 1,
            new_lines: kept as u32,
            header: format!("@@ -0,0 +1,{kept} @@ (untracked file)"),
            lines,
        }]
    };
    FileDiff {
        old_path: "/dev/null".to_string(),
        new_path: rel_path.to_string(),
        is_binary: false,
        is_new_file: true,
        is_deleted_file: false,
        is_renamed: false,
        old_mode: None,
        new_mode: Some("100644".to_string()),
        hunks,
        additions: total_lines,
        deletions: 0,
        truncated,
        total_lines,
    }
}

/// Converts a unified `FileDiff` into aligned Side-by-Side rows.
pub fn to_split_rows(file_diff: &FileDiff) -> Vec<SplitDiffRow> {
    let mut rows = Vec::new();
    for (hunk_idx, hunk) in file_diff.hunks.iter().enumerate() {
        rows.push(SplitDiffRow {
            hunk_index: hunk_idx,
            hunk_header: Some(hunk.header.clone()),
            left: None,
            right: None,
            left_line_idx: None,
            right_line_idx: None,
        });

        let mut i = 0;
        let lines = &hunk.lines;
        while i < lines.len() {
            match lines[i].kind {
                DiffLineKind::Context => {
                    rows.push(SplitDiffRow {
                        hunk_index: hunk_idx,
                        hunk_header: None,
                        left: Some(lines[i].clone()),
                        right: Some(lines[i].clone()),
                        left_line_idx: Some(i),
                        right_line_idx: Some(i),
                    });
                    i += 1;
                }
                DiffLineKind::Deletion | DiffLineKind::Addition => {
                    let mut dels: Vec<(usize, DiffLine)> = Vec::new();
                    let mut adds: Vec<(usize, DiffLine)> = Vec::new();
                    while i < lines.len() && lines[i].kind == DiffLineKind::Deletion {
                        dels.push((i, lines[i].clone()));
                        i += 1;
                    }
                    while i < lines.len() && lines[i].kind == DiffLineKind::Addition {
                        adds.push((i, lines[i].clone()));
                        i += 1;
                    }
                    let pair_len = dels.len().max(adds.len());
                    for k in 0..pair_len {
                        let left_pair = dels.get(k);
                        let right_pair = adds.get(k);
                        rows.push(SplitDiffRow {
                            hunk_index: hunk_idx,
                            hunk_header: None,
                            left: left_pair.map(|(_, l)| l.clone()),
                            right: right_pair.map(|(_, l)| l.clone()),
                            left_line_idx: left_pair.map(|(idx, _)| *idx),
                            right_line_idx: right_pair.map(|(idx, _)| *idx),
                        });
                    }
                }
                DiffLineKind::NoNewline => {
                    i += 1;
                }
            }
        }
    }
    rows
}
