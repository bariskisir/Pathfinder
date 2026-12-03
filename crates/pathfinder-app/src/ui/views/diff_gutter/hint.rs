use crate::state::{GutterHoverActionKind, HoveredGutterBlock};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Hsla, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

/// Renders a fixed-height-safe live hover preview pill explaining what clicking the hovered
/// `»`, `«`, or `×` action button will perform on the highlighted code block.
pub(crate) fn render_gutter_hover_hint(
    hovered: Option<&HoveredGutterBlock>,
    prefixes: &[&'static str],
    selector: &'static str,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> Option<gpui_kit::AnyElement> {
    let h = hovered.filter(|item| prefixes.contains(&item.prefix))?;
    let cnt = h.line_count.max(1).to_string();
    let white: Hsla = gpui_kit::rgb(0xFFFFFF).into();
    let dark_ink: Hsla = gpui_kit::rgb(0x111111).into();
    let (label, pill_bg, pill_fg) = match h.action {
        GutterHoverActionKind::StageToLeft => (
            cat.tf("diff.hover_stage_block", &[("count", &cnt)]),
            color_to_hsla(p.accent_blue),
            color_to_hsla(p.accent_blue_fg),
        ),
        GutterHoverActionKind::RevertToRight => (
            cat.tf("diff.hover_revert_block", &[("count", &cnt)]),
            color_to_hsla(p.git_modified),
            dark_ink,
        ),
        GutterHoverActionKind::DiscardAddedRight => (
            cat.tf("diff.hover_discard_added", &[("count", &cnt)]),
            color_to_hsla(p.error_fg),
            white,
        ),
        GutterHoverActionKind::UnstageToRight => (
            cat.tf("diff.hover_unstage_block", &[("count", &cnt)]),
            color_to_hsla(p.git_modified),
            dark_ink,
        ),
        GutterHoverActionKind::UnstageAdded => (
            cat.tf("diff.hover_unstage_added", &[("count", &cnt)]),
            color_to_hsla(p.error_fg),
            white,
        ),
        GutterHoverActionKind::ConflictUseOurs => (
            cat.t("diff.hover_conflict_ours").to_string(),
            color_to_hsla(p.accent_blue),
            color_to_hsla(p.accent_blue_fg),
        ),
        GutterHoverActionKind::ConflictUseTheirs => (
            cat.t("diff.hover_conflict_theirs").to_string(),
            color_to_hsla(p.graph_ref_remote),
            white,
        ),
        GutterHoverActionKind::ConflictClear => (
            cat.t("diff.hover_conflict_clear").to_string(),
            color_to_hsla(p.error_fg),
            white,
        ),
        GutterHoverActionKind::CopyAllLeftToRight => (
            cat.t("diff.hover_copy_all_left").to_string(),
            color_to_hsla(p.git_modified),
            dark_ink,
        ),
        GutterHoverActionKind::CopyAllRightToCenter => (
            cat.t("diff.hover_copy_all_right").to_string(),
            color_to_hsla(p.accent_blue),
            color_to_hsla(p.accent_blue_fg),
        ),
        GutterHoverActionKind::ClearEditor => (
            cat.t("diff.hover_clear_editor").to_string(),
            color_to_hsla(p.error_fg),
            white,
        ),
    };

    Some(
        div()
            .id(selector)
            .debug_selector(move || selector.to_string())
            .px(px(8.0))
            .py(px(1.5))
            .rounded(px(4.0))
            .bg(pill_bg)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(pill_fg)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(label)
            .into_any_element(),
    )
}
