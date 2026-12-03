use super::{FileDiff, parse_unified_diff_with_limit};
use similar::TextDiff;

/// Computes an in-memory unified `FileDiff` (with optional word-level highlights)
/// between `left` and `right` without spawning a `git` subprocess.
pub fn diff_texts_in_memory(
    rel_path: &str,
    left: &str,
    right: &str,
    context_lines: usize,
    word_level: bool,
    max_lines: usize,
) -> Vec<FileDiff> {
    if left == right {
        return Vec::new();
    }
    let diff = TextDiff::from_lines(left, right);
    let mut udiff = diff.unified_diff();
    udiff.context_radius(context_lines);
    let body = udiff
        .header(&format!("a/{rel_path}"), &format!("b/{rel_path}"))
        .to_string();
    if body.trim().is_empty() {
        return Vec::new();
    }
    let raw = format!("diff --git a/{rel_path} b/{rel_path}\n{body}");
    parse_unified_diff_with_limit(&raw, word_level, max_lines)
}
