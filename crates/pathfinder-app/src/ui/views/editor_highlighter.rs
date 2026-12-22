use crate::theme_bridge::{ActivePalette, color_to_hsla};
use crate::ui::working_tree::syntax_token_color;
use gpui_kit::component::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
    InputHighlighterFactory, Rope,
};
use gpui_kit::{Context, HighlightStyle, SharedString, Window};
use pathfinder_core::{PathFinderPalette, SyntaxTokenKind, highlight_line};
use std::ops::Range;
use std::rc::Rc;

const MAX_HIGHLIGHT_BYTES: usize = 2 * 1024 * 1024;
const MAX_LINE_BYTES: usize = 8 * 1024;

struct PathfinderSyntaxHighlighter {
    file_path: SharedString,
    spans: Vec<(Range<usize>, HighlightStyle)>,
}

impl PathfinderSyntaxHighlighter {
    fn new(file_path: &str) -> Self {
        Self {
            file_path: SharedString::from(file_path.to_string()),
            spans: Vec::new(),
        }
    }

    fn rebuild(&mut self, text: &Rope, palette: &PathFinderPalette) {
        self.spans.clear();
        let len = text.len();
        if len == 0 || len > MAX_HIGHLIGHT_BYTES || self.file_path.is_empty() {
            return;
        }
        let fg = color_to_hsla(palette.editor_fg);
        let full = text.to_string();
        let mut line_start = 0usize;

        for raw_line in full.split_inclusive('\n') {
            let line_no_nl = raw_line.strip_suffix('\n').unwrap_or(raw_line);
            let clean = line_no_nl.strip_suffix('\r').unwrap_or(line_no_nl);
            if !clean.is_empty() && clean.len() <= MAX_LINE_BYTES {
                let mut offset = 0usize;
                for (kind, tok) in highlight_line(&self.file_path, clean) {
                    let end = (offset + tok.len()).min(clean.len());
                    if kind != SyntaxTokenKind::Plain
                        && end > offset
                        && clean.is_char_boundary(offset)
                        && clean.is_char_boundary(end)
                    {
                        let color = syntax_token_color(kind, fg, palette);
                        self.spans.push((
                            (line_start + offset)..(line_start + end),
                            HighlightStyle {
                                color: Some(color),
                                ..Default::default()
                            },
                        ));
                    }
                    offset = end;
                }
            }
            line_start += raw_line.len();
        }
    }
}

impl InputHighlighter for PathfinderSyntaxHighlighter {
    fn language(&self) -> SharedString {
        self.file_path.clone()
    }

    fn update(
        &mut self,
        _edit: Option<InputEdit>,
        text: &Rope,
        _folding: bool,
        _window: &mut Window,
        cx: &mut Context<EditorState>,
    ) {
        let palette = cx
            .try_global::<ActivePalette>()
            .map(|g| g.palette.clone())
            .unwrap_or_else(PathFinderPalette::dark);
        self.rebuild(text, &palette);
    }

    fn styles(
        &self,
        range: &Range<usize>,
        _resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        if range.start >= range.end {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut cursor = range.start;
        let idx = self.spans.partition_point(|(r, _)| r.end <= range.start);
        for (span, style) in self.spans[idx..].iter() {
            if span.start >= range.end {
                break;
            }
            let s = span.start.max(cursor);
            let e = span.end.min(range.end);
            if s > cursor {
                out.push((cursor..s, HighlightStyle::default()));
            }
            if e > s {
                out.push((s..e, *style));
                cursor = e;
            }
        }
        if cursor < range.end {
            out.push((cursor..range.end, HighlightStyle::default()));
        }
        out
    }

    fn fold_ranges(&self, _text: &Rope) -> Vec<FoldRange> {
        Vec::new()
    }
}

/// Returns a factory bridging `gpui-kit`'s `EditorState` highlighting to `pathfinder-core`
/// syntax rules (`file_path` passed via `EditorState::set_highlighter`).
pub(crate) fn pathfinder_syntax_highlighter_factory() -> InputHighlighterFactory {
    Rc::new(|file_path: &str| {
        if file_path.trim().is_empty() {
            None
        } else {
            Some(Box::new(PathfinderSyntaxHighlighter::new(file_path)))
        }
    })
}
