use crate::state::{DIFF_CODE_LINE_HEIGHT, DIFF_LINE_HEIGHT};

fn char_display_cols(c: char) -> usize {
    if c == '\t' {
        4
    } else if matches!(
        c,
        '\u{1100}'..='\u{115F}'
            | '\u{2E80}'..='\u{9FFF}'
            | '\u{AC00}'..='\u{D7AF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FF01}'..='\u{FF60}'
            | '\u{FFE0}'..='\u{FFE6}'
    ) {
        2
    } else {
        1
    }
}

pub(crate) fn display_char_len(s: &str) -> usize {
    s.chars().map(char_display_cols).sum()
}

pub(crate) fn count_wrapped_lines(text: &str, cols_per_line: usize) -> usize {
    let cols = cols_per_line.max(16);
    if text.is_empty() {
        return 1;
    }
    let mut lines = 1usize;
    let mut cur = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            let mut ws = 0usize;
            while let Some(&c) = chars.peek() {
                if !c.is_whitespace() {
                    break;
                }
                ws += char_display_cols(c);
                chars.next();
            }
            if cur + ws <= cols {
                cur += ws;
            } else if cur == 0 {
                let extra = ws / cols;
                lines += extra;
                cur = ws % cols;
            } else {
                cur = cols;
            }
        } else {
            let mut word = 0usize;
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                word += char_display_cols(c);
                chars.next();
            }
            if cur > 0 && cur + word > cols {
                lines += 1;
                cur = 0;
            }
            if word <= cols {
                cur += word;
            } else {
                let extra = (word - 1) / cols;
                lines += extra;
                cur = word - extra * cols;
            }
        }
    }
    lines.clamp(1, 32)
}

pub(crate) fn wrapped_text_height(text: &str, cols_per_line: usize, word_wrap: bool) -> f32 {
    if !word_wrap {
        return DIFF_LINE_HEIGHT;
    }
    let lines = count_wrapped_lines(text, cols_per_line);
    if lines <= 1 { DIFF_LINE_HEIGHT } else { (lines as f32) * DIFF_CODE_LINE_HEIGHT + 1.0 }
}

pub(crate) fn estimate_split_cols(
    viewport_width_px: f32,
    show_line_numbers: bool,
    line_no_w: f32,
    gutter_w: f32,
) -> usize {
    let pane_w = ((viewport_width_px - 12.0 - gutter_w) * 0.5).max(80.0);
    let chrome_w = 4.0 + if show_line_numbers { line_no_w } else { 6.0 } + 6.0;
    let code_px = (pane_w - chrome_w).max(60.0);
    (code_px / 6.9).floor().clamp(16.0, 400.0) as usize
}

pub(crate) fn wrapped_line_height(char_count: usize, cols_per_line: usize, word_wrap: bool) -> f32 {
    if !word_wrap {
        return DIFF_LINE_HEIGHT;
    }
    let cols = cols_per_line.max(16);
    if char_count <= cols {
        DIFF_LINE_HEIGHT
    } else {
        let effective_cols = (cols * 92 / 100).max(16);
        let lines = char_count.div_ceil(effective_cols).clamp(1, 24);
        (lines as f32) * DIFF_CODE_LINE_HEIGHT + 1.0
    }
}
