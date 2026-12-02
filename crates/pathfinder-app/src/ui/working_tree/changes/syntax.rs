use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_styled_code_text;
use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{PathFinderPalette, SyntaxTokenKind};
use pathfinder_git::{DiffLine, DiffLineKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_split_cell(
    file_path: &str,
    line: Option<&DiffLine>,
    is_left: bool,
    base_bg: Hsla,
    empty_bg: Hsla,
    tint_bg: Hsla,
    word_bg: Hsla,
    gutter_accent: Hsla,
    fg: Hsla,
    muted: Hsla,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let Some(l) = line else {
        return div().size_full().bg(empty_bg);
    };
    let is_changed = matches!(l.kind, DiffLineKind::Addition | DiffLineKind::Deletion);
    let bg = if is_changed { tint_bg } else { base_bg };
    let gutter_col = if is_changed {
        gutter_accent
    } else {
        gpui_kit::transparent_black()
    };
    let no = if is_left {
        l.old_lineno.or(l.new_lineno)
    } else {
        l.new_lineno.or(l.old_lineno)
    }
    .map(|n| n.to_string())
    .unwrap_or_default();

    let mut cell = div()
        .size_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .bg(bg);
    cell = if word_wrap {
        cell.items_stretch()
    } else {
        cell.items_center()
    };

    cell.child(div().w(px(3.0)).h_full().flex_shrink_0().bg(gutter_col))
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(38.0))
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(muted)
                    .child(no),
            )
        })
        .when(!show_line_numbers, |el| {
            el.child(div().w(px(6.0)).flex_shrink_0())
        })
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .pr(px(4.0))
                .overflow_hidden()
                .child(render_styled_code_text(
                    file_path,
                    &l.content,
                    &l.inline_spans,
                    fg,
                    word_bg,
                    word_wrap,
                    p,
                )),
        )
}

pub(crate) fn syntax_token_color(kind: SyntaxTokenKind, fg: Hsla, p: &PathFinderPalette) -> Hsla {
    let dark = p.mode.is_dark();
    match kind {
        SyntaxTokenKind::Plain => fg,
        SyntaxTokenKind::Keyword => {
            if dark {
                gpui_kit::rgb(0xC586C0).into()
            } else {
                gpui_kit::rgb(0x7C2D8C).into()
            }
        }
        SyntaxTokenKind::TypeName => {
            if dark {
                gpui_kit::rgb(0x4EC9B0).into()
            } else {
                gpui_kit::rgb(0x16736E).into()
            }
        }
        SyntaxTokenKind::StringLit => {
            if dark {
                gpui_kit::rgb(0xCE9178).into()
            } else {
                gpui_kit::rgb(0xA31515).into()
            }
        }
        SyntaxTokenKind::Comment => color_to_hsla(p.muted_fg),
        SyntaxTokenKind::Number => {
            if dark {
                gpui_kit::rgb(0xB5CEA8).into()
            } else {
                gpui_kit::rgb(0x098658).into()
            }
        }
        SyntaxTokenKind::Attribute => {
            if dark {
                gpui_kit::rgb(0xDCDCAA).into()
            } else {
                gpui_kit::rgb(0x795E26).into()
            }
        }
    }
}
