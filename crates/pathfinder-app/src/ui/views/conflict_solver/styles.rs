use crate::state::{GutterHoverActionKind, HoveredGutterBlock};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::Hsla;
use pathfinder_core::PathFinderPalette;

pub(super) struct ConflictRowVisual {
    pub ours_bg: Hsla,
    pub ours_gutter: Hsla,
    pub ours_frame: Option<Hsla>,
    pub m_bg: Hsla,
    pub m_gutter: Hsla,
    pub m_frame: Option<Hsla>,
    pub theirs_bg: Hsla,
    pub theirs_gutter: Hsla,
    pub theirs_frame: Option<Hsla>,
    pub left_band: Hsla,
    pub right_band: Hsla,
    pub left_gutter_frame: Option<Hsla>,
    pub right_gutter_frame: Option<Hsla>,
}

fn alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = a;
    c
}

pub(super) fn compute_conflict_row_visual(
    block_id: usize,
    is_resolved: bool,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
) -> ConflictRowVisual {
    let dark = p.mode.is_dark();
    let accent = color_to_hsla(p.accent_blue);
    let err = color_to_hsla(p.error_fg);
    let theirs_col = color_to_hsla(p.graph_ref_remote);
    let hov_act = hovered
        .filter(|h| h.prefix == "cs" && h.block_id == block_id)
        .map(|h| h.action);

    let (ours_bg, ours_gutter, ours_frame) =
        if hov_act == Some(GutterHoverActionKind::ConflictUseOurs) {
            (
                alpha(accent, if dark { 0.30 } else { 0.22 }),
                accent,
                Some(accent),
            )
        } else {
            (
                color_to_hsla(p.merge_current_content_bg),
                color_to_hsla(p.merge_current_header_bg),
                None,
            )
        };
    let (theirs_bg, theirs_gutter, theirs_frame) =
        if hov_act == Some(GutterHoverActionKind::ConflictUseTheirs) {
            (
                alpha(theirs_col, if dark { 0.34 } else { 0.24 }),
                theirs_col,
                Some(theirs_col),
            )
        } else {
            (
                alpha(theirs_col, if dark { 0.22 } else { 0.14 }),
                theirs_col,
                None,
            )
        };
    let (m_bg, m_gutter, m_frame) = match hov_act {
        Some(GutterHoverActionKind::ConflictUseOurs) => (
            alpha(accent, if dark { 0.22 } else { 0.15 }),
            accent,
            Some(accent),
        ),
        Some(GutterHoverActionKind::ConflictUseTheirs) => (
            alpha(theirs_col, if dark { 0.24 } else { 0.16 }),
            theirs_col,
            Some(theirs_col),
        ),
        Some(GutterHoverActionKind::ConflictClear) => {
            (alpha(err, if dark { 0.30 } else { 0.20 }), err, Some(err))
        }
        _ => (
            if is_resolved {
                color_to_hsla(p.diff_inserted_line_bg)
            } else {
                color_to_hsla(p.diff_removed_line_bg)
            },
            if is_resolved {
                color_to_hsla(p.gutter_added)
            } else {
                color_to_hsla(p.git_conflict)
            },
            None,
        ),
    };

    let clear_frame = (hov_act == Some(GutterHoverActionKind::ConflictClear)).then_some(err);
    ConflictRowVisual {
        ours_bg,
        ours_gutter,
        ours_frame,
        m_bg,
        m_gutter,
        m_frame,
        theirs_bg,
        theirs_gutter,
        theirs_frame,
        left_band: match hov_act {
            Some(GutterHoverActionKind::ConflictUseOurs) => alpha(accent, 0.32),
            Some(GutterHoverActionKind::ConflictClear) => alpha(err, 0.28),
            _ => color_to_hsla(p.diff_hunk_bg),
        },
        right_band: match hov_act {
            Some(GutterHoverActionKind::ConflictUseTheirs) => alpha(theirs_col, 0.34),
            Some(GutterHoverActionKind::ConflictClear) => alpha(err, 0.28),
            _ => color_to_hsla(p.diff_hunk_bg),
        },
        left_gutter_frame: ours_frame.or(clear_frame),
        right_gutter_frame: theirs_frame.or(clear_frame),
    }
}
