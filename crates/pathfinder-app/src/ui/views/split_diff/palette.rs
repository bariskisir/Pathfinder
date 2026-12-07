use crate::state::GutterHoverActionKind;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::SplitBlockKind;
use gpui_kit::Hsla;
use pathfinder_core::PathFinderPalette;

#[derive(Clone, Copy)]
pub(crate) struct SplitBlockPalette {
    pub left_bg: Hsla,
    pub right_bg: Hsla,
    pub left_bar: Hsla,
    pub right_bar: Hsla,
    pub ribbon_fill: Hsla,
    pub stroke: Hsla,
    pub dim_right_delete: bool,
    pub is_hovered: bool,
}

fn with_alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = a;
    c
}

/// Computes soft, low-fatigue Left, Right, and Center Bezier ribbon colors for a change block,
/// using subtle red/green tints at rest and crisp focus accents only on hover.
pub(crate) fn compute_split_block_palette(
    kind: SplitBlockKind,
    is_active: bool,
    hover_action: Option<GutterHoverActionKind>,
    p: &PathFinderPalette,
) -> SplitBlockPalette {
    let dark = p.mode.is_dark();
    let accent = color_to_hsla(p.accent_blue);
    let err = color_to_hsla(p.error_fg);
    let added = color_to_hsla(p.gutter_added);
    let deleted = color_to_hsla(p.gutter_deleted);
    let modified = color_to_hsla(p.git_modified);

    if let Some(act) = hover_action {
        let (stroke, l_bg, r_bg, fill, dim) = match act {
            GutterHoverActionKind::StageToLeft => (
                accent,
                with_alpha(accent, if dark { 0.14 } else { 0.10 }),
                with_alpha(accent, if dark { 0.24 } else { 0.18 }),
                with_alpha(accent, if dark { 0.28 } else { 0.20 }),
                false,
            ),
            GutterHoverActionKind::RevertToRight | GutterHoverActionKind::UnstageToRight => {
                let dst = if kind == SplitBlockKind::PureDeletion {
                    with_alpha(added, if dark { 0.18 } else { 0.13 })
                } else {
                    with_alpha(modified, if dark { 0.18 } else { 0.13 })
                };
                (
                    with_alpha(modified, 0.85),
                    with_alpha(modified, if dark { 0.22 } else { 0.16 }),
                    dst,
                    with_alpha(modified, if dark { 0.26 } else { 0.18 }),
                    false,
                )
            }
            GutterHoverActionKind::DiscardAddedRight | GutterHoverActionKind::UnstageAdded => (
                err,
                with_alpha(err, if dark { 0.12 } else { 0.08 }),
                with_alpha(err, if dark { 0.24 } else { 0.18 }),
                with_alpha(err, if dark { 0.28 } else { 0.20 }),
                true,
            ),
            _ => (
                accent,
                with_alpha(accent, 0.15),
                with_alpha(accent, 0.20),
                with_alpha(accent, 0.24),
                false,
            ),
        };
        return SplitBlockPalette {
            left_bg: l_bg,
            right_bg: r_bg,
            left_bar: stroke,
            right_bar: stroke,
            ribbon_fill: fill,
            stroke,
            dim_right_delete: dim,
            is_hovered: true,
        };
    }

    let mod_bg = with_alpha(modified, if dark { 0.13 } else { 0.11 });
    let (left_bg, right_bg, left_bar, right_bar, ribbon_base, stroke_base) = match kind {
        SplitBlockKind::Modified => (
            mod_bg,
            mod_bg,
            with_alpha(modified, 0.72),
            with_alpha(modified, 0.72),
            modified,
            modified,
        ),
        SplitBlockKind::PureAddition => (
            color_to_hsla(p.editor_bg),
            color_to_hsla(p.diff_inserted_line_bg),
            with_alpha(added, 0.70),
            with_alpha(added, 0.75),
            added,
            added,
        ),
        SplitBlockKind::PureDeletion => (
            color_to_hsla(p.diff_removed_line_bg),
            color_to_hsla(p.editor_bg),
            with_alpha(deleted, 0.75),
            with_alpha(deleted, 0.70),
            deleted,
            deleted,
        ),
    };

    let fill_alpha = if is_active {
        if dark { 0.22 } else { 0.18 }
    } else if dark {
        0.13
    } else {
        0.12
    };
    let stroke = if is_active {
        with_alpha(color_to_hsla(p.focus_border), 0.70)
    } else {
        with_alpha(stroke_base, if dark { 0.48 } else { 0.46 })
    };

    SplitBlockPalette {
        left_bg,
        right_bg,
        left_bar: if is_active { stroke } else { left_bar },
        right_bar: if is_active { stroke } else { right_bar },
        ribbon_fill: with_alpha(ribbon_base, fill_alpha),
        stroke,
        dim_right_delete: false,
        is_hovered: false,
    }
}
