//! UTF-8-safe text utilities shared across Pathfinder crates.

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;

/// Returns a UTF-8-safe prefix containing at most `max_chars` Unicode scalar values.
pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}
