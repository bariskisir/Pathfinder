use super::model::SplitConnectorBlock;
use crate::foundation::PathFinderPalette;
use crate::state::{GutterHoverActionKind, HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::{DIFF_GUTTER_BTN_COL_W, SplitBlockKind, gutter_lane_btn};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};

fn side_lane(top_y: f32, height: f32, is_left: bool, col_count: usize) -> gpui_kit::Div {
    let gap_w = if col_count > 1 { (col_count - 1) as f32 } else { 0.0 };
    let lane_w = DIFF_GUTTER_BTN_COL_W * (col_count as f32) + gap_w;
    let base = div()
        .absolute()
        .top(px(top_y))
        .h(px(height))
        .w(px(lane_w))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .gap(px(1.0));
    if is_left { base.left(px(1.0)) } else { base.right(px(1.0)) }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_block_gutter_overlay(
    prefix: &'static str,
    block: &SplitConnectorBlock,
    left_span: Option<(f32, f32)>,
    right_span: Option<(f32, f32)>,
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
    let hov =
        |k: GutterHoverActionKind| Some(HoveredGutterBlock { prefix, block_id: bid, action: k, line_count: lcnt });

    let mut out = Vec::new();
    if is_wt && act.is_untracked_file {
        if let Some((ry, rh)) = right_span {
            let up = act.file_path.clone();
            let hk = GutterHoverActionKind::StageToLeft;
            out.push(
                side_lane(ry, rh, false, 1)
                    .child(gutter_lane_btn(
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
                if let Some((ry, rh)) = right_span {
                    let hk = GutterHoverActionKind::DiscardAddedRight;
                    out.push(
                        side_lane(ry, rh, false, 2)
                            .child(gutter_lane_btn(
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
                            .child(gutter_lane_btn(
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
                if let Some((ly, lh)) = left_span {
                    let hk = GutterHoverActionKind::RevertToRight;
                    out.push(
                        side_lane(ly, lh, true, 2)
                            .child(gutter_lane_btn(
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
                            .child(gutter_lane_btn(
                                format!("{prefix}-gutter-stage-{bid}"),
                                "×",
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
                if let Some((ly, lh)) = left_span {
                    let hk = GutterHoverActionKind::RevertToRight;
                    out.push(
                        side_lane(ly, lh, true, 1)
                            .child(gutter_lane_btn(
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
                if let Some((ry, rh)) = right_span {
                    out.push(
                        side_lane(ry, rh, false, 1)
                            .child(gutter_lane_btn(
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
        let target_span = if is_add { right_span } else { left_span };
        if let Some((ty, th)) = target_span {
            let (sym, hover_fg, hk) = if is_add {
                ("×", err_fg, GutterHoverActionKind::UnstageAdded)
            } else {
                ("»", mod_col, GutterHoverActionKind::UnstageToRight)
            };
            let un_l = act.line_indices.clone();
            out.push(
                side_lane(ty, th, !is_add, 1)
                    .child(gutter_lane_btn(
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
