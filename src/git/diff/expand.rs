use super::types::{DiffHunk, DiffLine, DiffLineKind, FileDiff};

pub fn count_file_lines(bytes: &[u8]) -> u32 {
    if bytes.is_empty() {
        return 0;
    }
    let newlines = bytes.iter().filter(|&&b| b == b'\n').count();
    let total = if bytes.last() == Some(&b'\n') { newlines } else { newlines + 1 };
    total.min(u32::MAX as usize) as u32
}

pub fn parse_file_lines_for_context(bytes: &[u8]) -> Vec<(String, bool)> {
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            out.push(decode_line_slice(&bytes[start..idx]));
            start = idx + 1;
        }
    }
    if start < bytes.len() {
        out.push(decode_line_slice(&bytes[start..]));
    }
    out
}

fn decode_line_slice(raw: &[u8]) -> (String, bool) {
    if let Some(stripped) = raw.strip_suffix(b"\r") {
        (String::from_utf8_lossy(stripped).into_owned(), true)
    } else {
        (String::from_utf8_lossy(raw).into_owned(), false)
    }
}

fn format_hunk_header(hunk: &DiffHunk) -> String {
    format!("@@ -{},{} +{},{} @@", hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines)
}

fn build_context_lines(
    old_start: u32,
    new_start: u32,
    count: u32,
    file_lines: &[(String, bool)],
) -> Option<Vec<DiffLine>> {
    let start_idx = new_start.checked_sub(1)? as usize;
    let end_idx = start_idx.checked_add(count as usize)?;
    if end_idx > file_lines.len() {
        return None;
    }
    let mut out = Vec::with_capacity(count as usize);
    for offset in 0..count {
        let (content, has_cr) = &file_lines[start_idx + offset as usize];
        out.push(DiffLine {
            kind: DiffLineKind::Context,
            old_lineno: Some(old_start + offset),
            new_lineno: Some(new_start + offset),
            content: content.clone(),
            inline_spans: Vec::new(),
            has_cr: *has_cr,
        });
    }
    Some(out)
}

pub fn expand_file_diff_gap(fd: &mut FileDiff, gap_idx: usize, file_lines: &[(String, bool)]) -> bool {
    if fd.is_binary || fd.is_new_file || fd.is_deleted_file || fd.hunks.is_empty() {
        return false;
    }
    if gap_idx == 0 {
        let count = fd.hidden_lines_before_hunk(0);
        if count == 0 {
            return false;
        }
        let h0 = &mut fd.hunks[0];
        let old_start = h0.old_start.saturating_sub(count);
        let new_start = h0.new_start.saturating_sub(count);
        let Some(mut prefix) = build_context_lines(old_start, new_start, count, file_lines) else {
            return false;
        };
        prefix.append(&mut h0.lines);
        h0.lines = prefix;
        h0.old_start = old_start;
        h0.new_start = new_start;
        h0.old_lines = h0.old_lines.saturating_add(count);
        h0.new_lines = h0.new_lines.saturating_add(count);
        h0.header = format_hunk_header(h0);
        fd.total_lines = fd.total_lines.saturating_add(count as usize);
        return true;
    }

    if gap_idx < fd.hunks.len() {
        let count = fd.hidden_lines_before_hunk(gap_idx);
        if count == 0 {
            return false;
        }
        let prev_old_end = fd.hunks[gap_idx - 1].old_start.saturating_add(fd.hunks[gap_idx - 1].old_lines);
        let prev_new_end = fd.hunks[gap_idx - 1].new_start.saturating_add(fd.hunks[gap_idx - 1].new_lines);
        let Some(bridge) = build_context_lines(prev_old_end, prev_new_end, count, file_lines) else {
            return false;
        };
        let next = fd.hunks.remove(gap_idx);
        let prev = &mut fd.hunks[gap_idx - 1];
        prev.lines.extend(bridge);
        prev.lines.extend(next.lines);
        prev.old_lines = prev.old_lines.saturating_add(count).saturating_add(next.old_lines);
        prev.new_lines = prev.new_lines.saturating_add(count).saturating_add(next.new_lines);
        prev.header = format_hunk_header(prev);
        fd.total_lines = fd.total_lines.saturating_add(count as usize);
        return true;
    }

    if gap_idx == fd.hunks.len() {
        let total = file_lines.len().min(u32::MAX as usize) as u32;
        fd.new_file_lines = Some(total);
        let count = fd.hidden_lines_after_last_hunk();
        if count == 0 {
            return false;
        }
        let last = &mut fd.hunks[gap_idx - 1];
        let old_start = last.old_start.saturating_add(last.old_lines);
        let new_start = last.new_start.saturating_add(last.new_lines);
        let Some(suffix) = build_context_lines(old_start, new_start, count, file_lines) else {
            return false;
        };
        last.lines.extend(suffix);
        last.old_lines = last.old_lines.saturating_add(count);
        last.new_lines = last.new_lines.saturating_add(count);
        last.header = format_hunk_header(last);
        fd.total_lines = fd.total_lines.saturating_add(count as usize);
        return true;
    }

    false
}

#[cfg(test)]
#[path = "../../../tests/app/unit/diff_expand.rs"]
mod tests;
