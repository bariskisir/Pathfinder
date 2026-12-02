use super::block_actions::render_block_actions;
use super::layout::CS_HEADER_ROW_HEIGHT;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ConflictResolution;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_conflict_header_row(
    bid: usize,
    ord: usize,
    has_base: bool,
    resolution: &ConflictResolution,
    is_active: bool,
    p: &PathFinderPalette,
    cat_v: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let panel = color_to_hsla(p.panel_bg);
    let fg = color_to_hsla(p.editor_fg);
    let focus_border = color_to_hsla(p.focus_border);
    let resolved_bg = color_to_hsla(p.diff_inserted_line_bg);
    let resolved_gutter = color_to_hsla(p.gutter_added);
    let unresolved_bg = color_to_hsla(p.diff_removed_line_bg);
    let unresolved_gutter = color_to_hsla(p.git_conflict);

    let is_resolved = *resolution != ConflictResolution::Unresolved;
    let res_tag = match resolution {
        ConflictResolution::Unresolved => cat_v.t("conflict.status_unresolved"),
        ConflictResolution::Ours => cat_v.t("conflict.status_ours"),
        ConflictResolution::Theirs => cat_v.t("conflict.status_theirs"),
        ConflictResolution::Base => cat_v.t("conflict.status_base"),
        ConflictResolution::BothOursFirst => cat_v.t("conflict.status_both_ours"),
        ConflictResolution::BothTheirsFirst => cat_v.t("conflict.status_both_theirs"),
        ConflictResolution::Custom(_) => cat_v.t("conflict.status_custom"),
    };

    let actions_row = render_block_actions(bid, ord, has_base, resolution, p, cat_v, cx);
    let header_border = if is_active {
        focus_border
    } else if is_resolved {
        resolved_gutter
    } else {
        unresolved_gutter
    };

    div()
        .id(SharedString::from(format!("cs-hdr-{bid}")))
        .h(px(CS_HEADER_ROW_HEIGHT))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .bg(if is_active {
            color_to_hsla(p.diff_hunk_bg)
        } else {
            panel
        })
        .border_y_1()
        .border_color(header_border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .text_xs()
        .child(
            div()
                .id(SharedString::from(format!("cs-hdr-lbl-{bid}")))
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .overflow_hidden()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.conflict_current_idx = ord;
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(4.0))
                        .h(px(16.0))
                        .rounded(px(2.0))
                        .bg(if is_resolved {
                            resolved_gutter
                        } else {
                            unresolved_gutter
                        }),
                )
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .whitespace_nowrap()
                        .child(format!("{} #{}", cat_v.t("conflict.block_label"), ord + 1)),
                )
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .bg(if is_resolved {
                            resolved_bg
                        } else {
                            unresolved_bg
                        })
                        .text_color(if is_resolved {
                            color_to_hsla(p.git_added)
                        } else {
                            color_to_hsla(p.git_conflict)
                        })
                        .whitespace_nowrap()
                        .child(res_tag.to_string()),
                ),
        )
        .child(actions_row)
        .into_any_element()
}
