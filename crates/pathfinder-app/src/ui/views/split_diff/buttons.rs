use super::model::SplitConnectorBlock;
use crate::state::{GutterHoverActionKind, HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::{SplitBlockKind, gutter_icon_btn};
use gpui_kit::{Context, Hsla, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

/// Renders the overlaid `»`, `«`, and `×` action buttons aligned inside a Bezier connector ribbon.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_block_gutter_overlay(
    prefix: &'static str,
    block: &SplitConnectorBlock,
    btn_top_y: f32,
    hovered: Option<&HoveredGutterBlock>,
    is_wt: bool,
    is_staged: bool,
    is_file_compare: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let act = &block.action;
    let (bid, h_idx, lcnt) = (act.block_id, act.hunk_idx, act.line_count);
    let err_fg = color_to_hsla(p.error_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let mod_col = color_to_hsla(p.git_modified);
    let white: Hsla = gpui_kit::rgb(0xFFFFFF).into();
    let dark_ink: Hsla = gpui_kit::rgb(0x111111).into();

    let is_hov = |k: GutterHoverActionKind| {
        hovered.is_some_and(|h| h.prefix == prefix && h.block_id == bid && h.action == k)
    };
    let hov = |k: GutterHoverActionKind| {
        Some(HoveredGutterBlock {
            prefix,
            block_id: bid,
            action: k,
            line_count: lcnt,
        })
    };

    let mut row = div()
        .absolute()
        .top(px(btn_top_y))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(17.0))
        .px(px(3.0))
        .flex()
        .items_center()
        .gap(px(2.0));

    if is_wt && act.is_untracked_file {
        let up = act.file_path.clone();
        let hk = GutterHoverActionKind::StageToLeft;
        row = row.justify_end().child(gutter_icon_btn(
            format!("{prefix}-gutter-stage-{bid}"),
            "«",
            accent,
            accent,
            accent_fg,
            hov(hk),
            is_hov(hk),
            move |this, cx| {
                if is_file_compare {
                    this.file_compare_stage_file(cx);
                } else {
                    this.stage_single_file(up.clone(), cx);
                }
            },
            cx,
        ));
    } else if is_wt {
        let is_add = act.kind == SplitBlockKind::PureAddition;
        let (sym, fg, bg, afg, hk) = if is_add {
            (
                "×",
                err_fg,
                err_fg,
                white,
                GutterHoverActionKind::DiscardAddedRight,
            )
        } else {
            (
                "»",
                mod_col,
                mod_col,
                dark_ink,
                GutterHoverActionKind::RevertToRight,
            )
        };
        let (rev_l, stg_l) = (act.line_indices.clone(), act.line_indices.clone());
        let stg_hk = GutterHoverActionKind::StageToLeft;
        row = if is_add {
            row.justify_end()
        } else {
            row.justify_between()
        }
        .child(gutter_icon_btn(
            format!("{prefix}-gutter-revert-{bid}"),
            sym,
            fg,
            bg,
            afg,
            hov(hk),
            is_hov(hk),
            move |this, cx| {
                if is_file_compare {
                    this.file_compare_revert_lines(h_idx, rev_l.clone(), cx);
                } else {
                    this.discard_diff_lines(h_idx, rev_l.clone(), cx);
                }
            },
            cx,
        ))
        .child(gutter_icon_btn(
            format!("{prefix}-gutter-stage-{bid}"),
            "«",
            accent,
            accent,
            accent_fg,
            hov(stg_hk),
            is_hov(stg_hk),
            move |this, cx| {
                if is_file_compare {
                    this.file_compare_stage_lines(h_idx, stg_l.clone(), cx);
                } else {
                    this.stage_diff_lines(h_idx, stg_l.clone(), cx);
                }
            },
            cx,
        ));
    } else if is_staged {
        let is_add = act.kind == SplitBlockKind::PureAddition;
        let (sym, fg, bg, afg, hk) = if is_add {
            (
                "×",
                err_fg,
                err_fg,
                white,
                GutterHoverActionKind::UnstageAdded,
            )
        } else {
            (
                "»",
                mod_col,
                mod_col,
                dark_ink,
                GutterHoverActionKind::UnstageToRight,
            )
        };
        let un_l = act.line_indices.clone();
        row = row.justify_center().child(gutter_icon_btn(
            format!("{prefix}-gutter-unstage-{bid}"),
            sym,
            fg,
            bg,
            afg,
            hov(hk),
            is_hov(hk),
            move |this, cx| {
                if is_file_compare {
                    this.file_compare_unstage_lines(h_idx, un_l.clone(), cx);
                } else {
                    this.unstage_diff_lines(h_idx, un_l.clone(), cx);
                }
            },
            cx,
        ));
    }
    row.into_any_element()
}
