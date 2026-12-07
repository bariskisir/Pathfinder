use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use crate::ui::views::{pill_btn, toggle_pill_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ConflictResolution;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_action_bar(
    total_conflicts: usize,
    active_conflict_idx: usize,
    word_wrap: bool,
    manual_edit: bool,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let counter_badge = if total_conflicts > 0 {
        let cur_s = (active_conflict_idx + 1).to_string();
        let tot_s = total_conflicts.to_string();
        cat.tf(
            "conflict.conflict_counter",
            &[("current", &cur_s), ("total", &tot_s)],
        )
    } else {
        cat.t("conflict.all_resolved").to_string()
    };

    div()
        .h(px(30.0))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.diff_hunk_bg))
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.diff_hunk_fg))
                        .whitespace_nowrap()
                        .child(counter_badge),
                )
                .child(pill_btn(
                    "cs-prev".into(),
                    format!("▲ {}", cat.t("conflict.prev_conflict")),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| this.navigate_conflict(-1, cx)),
                ))
                .child(pill_btn(
                    "cs-next".into(),
                    format!("▼ {}", cat.t("conflict.next_conflict")),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| this.navigate_conflict(1, cx)),
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .when_some(
                    render_gutter_hover_hint(
                        hovered,
                        &["cs", "cs_ed"],
                        "cs-gutter-hover-hint",
                        p,
                        cat,
                    ),
                    gpui_kit::ParentElement::child,
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(5.0))
                .child(pill_btn(
                    "cs-all-ours".into(),
                    cat.t("conflict.take_all_ours").to_string(),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| {
                        this.resolve_all_conflicts(ConflictResolution::Ours, cx);
                    }),
                ))
                .child(pill_btn(
                    "cs-all-theirs".into(),
                    cat.t("conflict.take_all_theirs").to_string(),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| {
                        this.resolve_all_conflicts(ConflictResolution::Theirs, cx);
                    }),
                ))
                .child(pill_btn(
                    "cs-all-both".into(),
                    cat.t("conflict.take_all_both").to_string(),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| {
                        this.resolve_all_conflicts(ConflictResolution::BothOursFirst, cx);
                    }),
                ))
                .child(toggle_pill_btn(
                    "cs-edit-result".into(),
                    cat.t("conflict.edit_result").to_string(),
                    manual_edit,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_conflict_manual_edit(cx)),
                ))
                .child(toggle_pill_btn(
                    "cs-wrap".into(),
                    cat.t("changes.word_wrap").to_string(),
                    word_wrap,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_diff_word_wrap(cx)),
                )),
        )
}
