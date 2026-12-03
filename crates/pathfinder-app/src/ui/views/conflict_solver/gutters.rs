use crate::state::{GutterHoverActionKind, HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::{DIFF_GUTTER_WIDTH, gutter_icon_btn};
use gpui_kit::{
    Context, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConflictResolution;

pub(super) fn empty_gutter(bg: Hsla, border: Hsla) -> gpui_kit::AnyElement {
    div()
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .border_x_1()
        .border_color(border)
        .bg(bg)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn conflict_side_gutter(
    is_left: bool,
    block_id: usize,
    is_block_start: bool,
    is_block_end: bool,
    hovered: Option<&HoveredGutterBlock>,
    band_bg: Hsla,
    frame_col: Option<Hsla>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let border = frame_col.unwrap_or_else(|| color_to_hsla(p.border));
    let mut strip = div()
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .border_x_1()
        .border_color(border)
        .bg(band_bg)
        .when(is_block_start, |el| {
            el.when_some(frame_col, |e, c| e.border_t_2().border_color(c))
        })
        .when(is_block_end, |el| {
            el.when_some(frame_col, |e, c| e.border_b_2().border_color(c))
        })
        .px(px(2.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(2.0));

    if !is_block_start {
        return strip.into_any_element();
    }

    let err_fg = color_to_hsla(p.error_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let theirs_col = color_to_hsla(p.graph_ref_remote);
    let white: Hsla = gpui_kit::rgb(0xFFFFFF).into();

    let is_hov = |kind: GutterHoverActionKind| {
        hovered.is_some_and(|h| h.prefix == "cs" && h.block_id == block_id && h.action == kind)
    };
    let hov = |kind: GutterHoverActionKind| {
        Some(HoveredGutterBlock {
            prefix: "cs",
            block_id,
            action: kind,
            line_count: 1,
        })
    };

    if is_left {
        let h_ours = GutterHoverActionKind::ConflictUseOurs;
        let h_clr = GutterHoverActionKind::ConflictClear;
        strip = strip
            .child(gutter_icon_btn(
                format!("cs-gutter-ours-{block_id}"),
                "»",
                accent,
                accent,
                accent_fg,
                hov(h_ours),
                is_hov(h_ours),
                move |this, cx| {
                    this.resolve_conflict_block(block_id, ConflictResolution::Ours, cx);
                },
                cx,
            ))
            .child(gutter_icon_btn(
                format!("cs-gutter-clear-l-{block_id}"),
                "×",
                err_fg,
                err_fg,
                white,
                hov(h_clr),
                is_hov(h_clr),
                move |this, cx| {
                    this.resolve_conflict_block(block_id, ConflictResolution::Unresolved, cx);
                },
                cx,
            ));
    } else {
        let h_theirs = GutterHoverActionKind::ConflictUseTheirs;
        let h_clr = GutterHoverActionKind::ConflictClear;
        strip = strip
            .child(gutter_icon_btn(
                format!("cs-gutter-clear-r-{block_id}"),
                "×",
                err_fg,
                err_fg,
                white,
                hov(h_clr),
                is_hov(h_clr),
                move |this, cx| {
                    this.resolve_conflict_block(block_id, ConflictResolution::Unresolved, cx);
                },
                cx,
            ))
            .child(gutter_icon_btn(
                format!("cs-gutter-theirs-{block_id}"),
                "«",
                theirs_col,
                theirs_col,
                white,
                hov(h_theirs),
                is_hov(h_theirs),
                move |this, cx| {
                    this.resolve_conflict_block(block_id, ConflictResolution::Theirs, cx);
                },
                cx,
            ));
    }
    strip.into_any_element()
}
