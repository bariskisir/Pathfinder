use crate::theme_bridge::color_to_hsla;
use gpui_kit::Hsla;
use pathfinder_core::{PathFinderPalette, SyntaxTokenKind};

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
