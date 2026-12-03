use super::headers::{apply_file_header_line, parse_diff_git_header, parse_hunk_header};
use super::types::{DiffHunk, DiffLine, DiffLineKind, FileDiff};
use super::word_diff::{MAX_WORD_DIFF_HUNK_LINES, compute_inline_word_highlights};

/// Parses Git unified diff output into structured `FileDiff` objects with optional
/// intra-line word-level highlighting (unlimited line cap).
pub fn parse_unified_diff(raw: &str, compute_word_diff: bool) -> Vec<FileDiff> {
    parse_unified_diff_with_limit(raw, compute_word_diff, 0)
}

/// Parses Git unified diff output into structured `FileDiff` objects with a per-file
/// `max_lines` safety cap (`0` = unlimited) and CPU-safe word-diff guards.
pub fn parse_unified_diff_with_limit(
    raw: &str,
    compute_word_diff: bool,
    max_lines: usize,
) -> Vec<FileDiff> {
    let mut files: Vec<FileDiff> = Vec::new();
    let mut current_file: Option<FileDiff> = None;
    let mut current_hunk: Option<DiffHunk> = None;
    let mut old_line: u32 = 0;
    let mut new_line: u32 = 0;
    let mut file_kept_lines: usize = 0;

    let flush_hunk = |file: &mut Option<FileDiff>, hunk: &mut Option<DiffHunk>| {
        if let (Some(f), Some(mut h)) = (file.as_mut(), hunk.take()) {
            if compute_word_diff && h.lines.len() <= MAX_WORD_DIFF_HUNK_LINES {
                compute_inline_word_highlights(&mut h.lines);
            }
            if !h.lines.is_empty() {
                f.hunks.push(h);
            }
        }
    };

    let flush_file =
        |files: &mut Vec<FileDiff>, file: &mut Option<FileDiff>, hunk: &mut Option<DiffHunk>| {
            flush_hunk(file, hunk);
            if let Some(f) = file.take() {
                files.push(f);
            }
        };

    for raw_line in raw.split('\n') {
        let (line, has_cr) = match raw_line.strip_suffix('\r') {
            Some(stripped) => (stripped, true),
            None => (raw_line, false),
        };

        if let Some(rest) = line.strip_prefix("diff --git ") {
            flush_file(&mut files, &mut current_file, &mut current_hunk);
            file_kept_lines = 0;
            let (old_p, new_p) = parse_diff_git_header(rest);
            current_file = Some(FileDiff {
                old_path: old_p,
                new_path: new_p,
                is_binary: false,
                is_new_file: false,
                is_deleted_file: false,
                is_renamed: false,
                old_mode: None,
                new_mode: None,
                hunks: Vec::new(),
                additions: 0,
                deletions: 0,
                truncated: false,
                total_lines: 0,
            });
            continue;
        }

        let Some(file) = current_file.as_mut() else {
            continue;
        };

        if current_hunk.is_none()
            && file.hunks.is_empty()
            && !file.truncated
            && apply_file_header_line(file, line)
        {
            continue;
        }

        if line.starts_with("@@ ")
            && let Some((os, ol, ns, nl)) = parse_hunk_header(line)
        {
            flush_hunk(&mut current_file, &mut current_hunk);
            old_line = os;
            new_line = ns;
            if max_lines == 0 || file_kept_lines < max_lines {
                current_hunk = Some(DiffHunk {
                    old_start: os,
                    old_lines: ol,
                    new_start: ns,
                    new_lines: nl,
                    header: line.to_string(),
                    lines: Vec::new(),
                });
            } else if let Some(f) = current_file.as_mut() {
                f.truncated = true;
            }
            continue;
        }

        let is_add = line.starts_with('+');
        let is_del = line.starts_with('-');
        let is_ctx = line.starts_with(' ');
        let is_nonl = line.starts_with("\\ No newline at end of file");

        if !(is_add || is_del || is_ctx || is_nonl) {
            continue;
        }

        if is_add {
            file.additions += 1;
            file.total_lines += 1;
        } else if is_del {
            file.deletions += 1;
            file.total_lines += 1;
        } else if is_ctx {
            file.total_lines += 1;
        }

        if max_lines > 0 && file_kept_lines >= max_lines {
            file.truncated = true;
            if is_add {
                new_line += 1;
            } else if is_del {
                old_line += 1;
            } else if is_ctx {
                old_line += 1;
                new_line += 1;
            }
            continue;
        }

        if let Some(hunk) = current_hunk.as_mut() {
            if let Some(content) = line.strip_prefix('+') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Addition,
                    old_lineno: None,
                    new_lineno: Some(new_line),
                    content: content.to_string(),
                    inline_spans: Vec::new(),
                    has_cr,
                });
                new_line += 1;
                file_kept_lines += 1;
            } else if let Some(content) = line.strip_prefix('-') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Deletion,
                    old_lineno: Some(old_line),
                    new_lineno: None,
                    content: content.to_string(),
                    inline_spans: Vec::new(),
                    has_cr,
                });
                old_line += 1;
                file_kept_lines += 1;
            } else if let Some(content) = line.strip_prefix(' ') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_lineno: Some(old_line),
                    new_lineno: Some(new_line),
                    content: content.to_string(),
                    inline_spans: Vec::new(),
                    has_cr,
                });
                old_line += 1;
                new_line += 1;
                file_kept_lines += 1;
            } else if is_nonl {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::NoNewline,
                    old_lineno: None,
                    new_lineno: None,
                    content: line.to_string(),
                    inline_spans: Vec::new(),
                    has_cr: false,
                });
            }
        }
    }

    flush_file(&mut files, &mut current_file, &mut current_hunk);
    files
}
