use super::model::SplitConnectorBlock;
use crate::state::{GutterHoverActionKind, HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::{SplitBlockKind, gutter_icon_btn};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

fn side_row(top_y: f32, left_aligned: bool) -> gpui_kit::Div {
    let base = div()
        .absolute()
        .top(px(top_y))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(15.0))
        .px(px(2.0))
        .flex()
        .items_center()
        .gap(px(1.0));
    if left_aligned {
        base.justify_start()
    } else {
        base.justify_end()
    }
}

/// Renders borderless `»`, `«`, and `×` action glyphs aligned against the left or right edge
/// of their Bezier connector mouth rather than centered over the pinched curve.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_block_gutter_overlay(
    prefix: &'static str,
    block: &SplitConnectorBlock,
    left_btn_y: Option<f32>,
    right_btn_y: Option<f32>,
    hovered: Option<&HoveredGutterBlock>,
    is_wt: bool,
    is_staged: bool,
    is_file_compare: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> Vec<AnyElement> {
    let act = &block.action;
    let (bid, h_idx, lcnt) = (act.block_id, act.hunk_idx, act.line_count);
    let ink = color_to_hsla(p.editor_fg);
    let err_fg = color_to_hsla(p.error_fg);
    let accent = color_to_hsla(p.accent_blue);
    let mod_col = color_to_hsla(p.git_modified);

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

    let mut out = Vec::new();
    if is_wt && act.is_untracked_file {
        if let Some(ry) = right_btn_y {
            let up = act.file_path.clone();
            let hk = GutterHoverActionKind::StageToLeft;
            out.push(
                side_row(ry, false)
                    .child(gutter_icon_btn(
                        format!("{prefix}-gutter-stage-{bid}"),
                        "«",
                        ink,
                        accent,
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
                    ))
                    .into_any_element(),
            );
        }
    } else if is_wt {
        let rev_l = act.line_indices.clone();
        let stg_l = act.line_indices.clone();
        let stg_hk = GutterHoverActionKind::StageToLeft;
        match act.kind {
            SplitBlockKind::PureAddition => {
                if let Some(ry) = right_btn_y {
                    let hk = GutterHoverActionKind::DiscardAddedRight;
                    out.push(
                        side_row(ry, false)
                            .child(gutter_icon_btn(
                                format!("{prefix}-gutter-revert-{bid}"),
                                "×",
                                ink,
                                err_fg,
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
                                ink,
                                accent,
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
                            ))
                            .into_any_element(),
                    );
                }
            }
            SplitBlockKind::PureDeletion => {
                if let Some(ly) = left_btn_y {
                    let hk = GutterHoverActionKind::RevertToRight;
                    out.push(
                        side_row(ly, true)
                            .child(gutter_icon_btn(
                                format!("{prefix}-gutter-revert-{bid}"),
                                "»",
                                ink,
                                mod_col,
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
                                ink,
                                accent,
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
                            ))
                            .into_any_element(),
                    );
                }
            }
            SplitBlockKind::Modified => {
                if let Some(ly) = left_btn_y {
                    let hk = GutterHoverActionKind::RevertToRight;
                    out.push(
                        side_row(ly, true)
                            .child(gutter_icon_btn(
                                format!("{prefix}-gutter-revert-{bid}"),
                                "»",
                                ink,
                                mod_col,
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
                            .into_any_element(),
                    );
                }
                if let Some(ry) = right_btn_y {
                    out.push(
                        side_row(ry, false)
                            .child(gutter_icon_btn(
                                format!("{prefix}-gutter-stage-{bid}"),
                                "«",
                                ink,
                                accent,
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
                            ))
                            .into_any_element(),
                    );
                }
            }
        }
    } else if is_staged {
        let is_add = act.kind == SplitBlockKind::PureAddition;
        let target_y = if is_add { right_btn_y } else { left_btn_y };
        if let Some(ty) = target_y {
            let (sym, hover_fg, hk) = if is_add {
                ("×", err_fg, GutterHoverActionKind::UnstageAdded)
            } else {
                ("»", mod_col, GutterHoverActionKind::UnstageToRight)
            };
            let un_l = act.line_indices.clone();
            out.push(
                side_row(ty, !is_add)
                    .child(gutter_icon_btn(
                        format!("{prefix}-gutter-unstage-{bid}"),
                        sym,
                        ink,
                        hover_fg,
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
                    ))
                    .into_any_element(),
            );
        }
    }
    out
}
