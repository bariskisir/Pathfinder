use crate::ui::working_tree::syntax_token_color;
use gpui_kit::{HighlightStyle, Hsla, IntoElement, ParentElement, Styled, StyledText, div, px};
use pathfinder_core::{PathFinderPalette, SyntaxTokenKind, highlight_line};
use pathfinder_git::InlineHighlightSpan;
use std::ops::Range;

/// Renders a single line of code with combined syntax highlighting and optional
/// intra-line word-diff background highlights using GPUI's native `StyledText`
/// so both wrapped and unwrapped lines shape cleanly without text overlap.
pub(crate) fn render_styled_code_text(
    file_path: &str,
    content: &str,
    inline_spans: &[InlineHighlightSpan],
    fg: Hsla,
    highlight_bg: Hsla,
    word_wrap: bool,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    if content.is_empty() {
        return div()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .line_height(px(18.0))
            .text_color(fg)
            .child(" ");
    }

    let len = content.len();
    let tokens = highlight_line(file_path, content);
    let mut token_ranges: Vec<(usize, usize, Option<Hsla>)> = Vec::with_capacity(tokens.len());
    let mut offset = 0usize;
    for (kind, tok_text) in tokens {
        let end = (offset + tok_text.len()).min(len);
        if end > offset && content.is_char_boundary(offset) && content.is_char_boundary(end) {
            let col = if kind == SyntaxTokenKind::Plain {
                None
            } else {
                Some(syntax_token_color(kind, fg, p))
            };
            token_ranges.push((offset, end, col));
        }
        offset = end;
    }

    let mut emph_ranges: Vec<(usize, usize)> = Vec::new();
    for span in inline_spans {
        if !span.emphasized {
            continue;
        }
        let s = span.start.min(len);
        let e = span.end.min(len);
        if s < e && content.is_char_boundary(s) && content.is_char_boundary(e) {
            emph_ranges.push((s, e));
        }
    }

    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    if emph_ranges.is_empty() {
        for (s, e, col) in token_ranges {
            if let Some(c) = col {
                highlights.push((
                    s..e,
                    HighlightStyle {
                        color: Some(c),
                        ..Default::default()
                    },
                ));
            }
        }
    } else {
        let mut points: Vec<usize> =
            Vec::with_capacity(2 + token_ranges.len() * 2 + emph_ranges.len() * 2);
        points.push(0);
        points.push(len);
        for &(s, e, _) in &token_ranges {
            points.push(s);
            points.push(e);
        }
        for &(s, e) in &emph_ranges {
            points.push(s);
            points.push(e);
        }
        points.sort_unstable();
        points.dedup();

        let mut tok_idx = 0usize;
        for win in points.windows(2) {
            let a = win[0];
            let b = win[1];
            if a >= b {
                continue;
            }
            while tok_idx < token_ranges.len() && token_ranges[tok_idx].1 <= a {
                tok_idx += 1;
            }
            let color = token_ranges
                .get(tok_idx)
                .filter(|&&(s, e, _)| s <= a && b <= e)
                .and_then(|&(_, _, c)| c);
            let is_emph = emph_ranges.iter().any(|&(s, e)| s <= a && b <= e);
            let background_color = is_emph.then_some(highlight_bg);
            if color.is_some() || background_color.is_some() {
                highlights.push((
                    a..b,
                    HighlightStyle {
                        color,
                        background_color,
                        ..Default::default()
                    },
                ));
            }
        }
    }

    let styled = if highlights.is_empty() {
        StyledText::new(content.to_string())
    } else {
        StyledText::new(content.to_string()).with_highlights(highlights)
    };

    let mut el = div()
        .flex_1()
        .min_w(px(0.0))
        .overflow_hidden()
        .line_height(px(18.0))
        .text_color(fg);
    if word_wrap {
        el = el.whitespace_normal();
    } else {
        el = el.whitespace_nowrap();
    }
    el.child(styled)
}
