use super::types::{DiffLine, DiffLineKind, InlineHighlightSpan};
use similar::{ChangeTag, TextDiff};

/// Maximum changed lines inside a single hunk before intra-line word diff is skipped
/// to prevent quadratic CPU spikes on huge generated/minified files.
pub(super) const MAX_WORD_DIFF_HUNK_LINES: usize = 300;
/// Maximum byte length of a single line for intra-line word diffing (skips minified bundles).
const MAX_WORD_DIFF_LINE_BYTES: usize = 1_000;

pub(super) fn compute_inline_word_highlights(lines: &mut [DiffLine]) {
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind != DiffLineKind::Deletion {
            i += 1;
            continue;
        }
        let del_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Deletion {
            i += 1;
        }
        let del_end = i;
        let add_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Addition {
            i += 1;
        }
        let add_end = i;

        let pair_count = (del_end - del_start).min(add_end - add_start);
        for offset in 0..pair_count {
            let old_len = lines[del_start + offset].content.len();
            let new_len = lines[add_start + offset].content.len();
            if old_len > MAX_WORD_DIFF_LINE_BYTES || new_len > MAX_WORD_DIFF_LINE_BYTES {
                continue;
            }
            let old_text = lines[del_start + offset].content.clone();
            let new_text = lines[add_start + offset].content.clone();
            let (old_spans, new_spans) = diff_line_words(&old_text, &new_text);
            lines[del_start + offset].inline_spans = old_spans;
            lines[add_start + offset].inline_spans = new_spans;
        }
    }
}

fn diff_line_words(
    old_line: &str,
    new_line: &str,
) -> (Vec<InlineHighlightSpan>, Vec<InlineHighlightSpan>) {
    let diff = TextDiff::from_words(old_line, new_line);
    let mut old_spans = Vec::new();
    let mut new_spans = Vec::new();
    let mut old_pos = 0usize;
    let mut new_pos = 0usize;

    for change in diff.iter_all_changes() {
        let len = change.value().len();
        match change.tag() {
            ChangeTag::Equal => {
                old_spans.push(InlineHighlightSpan {
                    start: old_pos,
                    end: old_pos + len,
                    emphasized: false,
                });
                new_spans.push(InlineHighlightSpan {
                    start: new_pos,
                    end: new_pos + len,
                    emphasized: false,
                });
                old_pos += len;
                new_pos += len;
            }
            ChangeTag::Delete => {
                old_spans.push(InlineHighlightSpan {
                    start: old_pos,
                    end: old_pos + len,
                    emphasized: true,
                });
                old_pos += len;
            }
            ChangeTag::Insert => {
                new_spans.push(InlineHighlightSpan {
                    start: new_pos,
                    end: new_pos + len,
                    emphasized: true,
                });
                new_pos += len;
            }
        }
    }
    (old_spans, new_spans)
}
