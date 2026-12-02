use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::{Context, IntoElement, ParentElement, SharedString, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ConflictResolution;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_block_actions(
    bid: usize,
    ord: usize,
    has_base: bool,
    resolution: &ConflictResolution,
    p: &PathFinderPalette,
    cat_v: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let widget = color_to_hsla(p.widget_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let ours_bg = color_to_hsla(p.merge_current_content_bg);
    let mut theirs_bg = color_to_hsla(p.graph_ref_remote);
    theirs_bg.a = if p.mode.is_dark() { 0.22 } else { 0.14 };

    let mut actions_row = div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(4.0))
        .child(pill_btn(
            SharedString::from(format!("cs-o-{bid}")),
            format!("← {}", cat_v.t("conflict.take_ours")),
            if *resolution == ConflictResolution::Ours {
                accent
            } else {
                ours_bg
            },
            if *resolution == ConflictResolution::Ours {
                accent_fg
            } else {
                fg
            },
            cx.listener(move |this, _, _, cx| {
                this.conflict_current_idx = ord;
                this.resolve_conflict_block(bid, ConflictResolution::Ours, cx);
            }),
        ))
        .child(pill_btn(
            SharedString::from(format!("cs-t-{bid}")),
            format!("{} →", cat_v.t("conflict.take_theirs")),
            if *resolution == ConflictResolution::Theirs {
                accent
            } else {
                theirs_bg
            },
            if *resolution == ConflictResolution::Theirs {
                accent_fg
            } else {
                fg
            },
            cx.listener(move |this, _, _, cx| {
                this.conflict_current_idx = ord;
                this.resolve_conflict_block(bid, ConflictResolution::Theirs, cx);
            }),
        ))
        .child(pill_btn(
            SharedString::from(format!("cs-b-{bid}")),
            cat_v.t("conflict.take_both").to_string(),
            if *resolution == ConflictResolution::BothOursFirst {
                accent
            } else {
                widget
            },
            if *resolution == ConflictResolution::BothOursFirst {
                accent_fg
            } else {
                fg
            },
            cx.listener(move |this, _, _, cx| {
                this.conflict_current_idx = ord;
                this.resolve_conflict_block(bid, ConflictResolution::BothOursFirst, cx);
            }),
        ));

    if has_base {
        actions_row = actions_row.child(pill_btn(
            SharedString::from(format!("cs-base-{bid}")),
            cat_v.t("conflict.base_header").to_string(),
            if *resolution == ConflictResolution::Base {
                accent
            } else {
                widget
            },
            if *resolution == ConflictResolution::Base {
                accent_fg
            } else {
                fg
            },
            cx.listener(move |this, _, _, cx| {
                this.conflict_current_idx = ord;
                this.resolve_conflict_block(bid, ConflictResolution::Base, cx);
            }),
        ));
    }

    actions_row.child(pill_btn(
        SharedString::from(format!("cs-reset-{bid}")),
        cat_v.t("conflict.reset").to_string(),
        widget,
        muted,
        cx.listener(move |this, _, _, cx| {
            this.conflict_current_idx = ord;
            this.resolve_conflict_block(bid, ConflictResolution::Unresolved, cx);
        }),
    ))
}
