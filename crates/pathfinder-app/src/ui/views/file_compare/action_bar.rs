use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use crate::ui::views::{pill_btn, toggle_pill_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_action_bar(
    total_changes: usize,
    active_change_idx: usize,
    compact: bool,
    word_wrap: bool,
    ignore_ws: bool,
    no_changes_lbl: &str,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let change_counter_badge = if total_changes > 0 {
        let cur_s = (active_change_idx + 1).to_string();
        let tot_s = total_changes.to_string();
        cat.tf(
            "compare.change_counter",
            &[("current", &cur_s), ("total", &tot_s)],
        )
    } else {
        no_changes_lbl.to_string()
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
                        .bg(if total_changes > 0 {
                            color_to_hsla(p.diff_hunk_bg)
                        } else {
                            widget_bg
                        })
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(if total_changes > 0 {
                            color_to_hsla(p.diff_hunk_fg)
                        } else {
                            muted
                        })
                        .whitespace_nowrap()
                        .child(change_counter_badge),
                )
                .child(pill_btn(
                    "fc-prev-change".into(),
                    format!("▲ {}", cat.t("compare.prev_change")),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| this.navigate_file_compare_change(-1, cx)),
                ))
                .child(pill_btn(
                    "fc-next-change".into(),
                    format!("▼ {}", cat.t("compare.next_change")),
                    widget_bg,
                    fg,
                    cx.listener(|this, _, _, cx| this.navigate_file_compare_change(1, cx)),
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
                        &["fc", "fc_ed"],
                        "fc-gutter-hover-hint",
                        p,
                        cat,
                    ),
                    |el, pill| el.child(pill),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(5.0))
                .child(toggle_pill_btn(
                    "fc-compact".into(),
                    if compact {
                        cat.t("changes.compact").to_string()
                    } else {
                        cat.t("changes.full_file").to_string()
                    },
                    compact,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_file_compare_compact(cx)),
                ))
                .child(toggle_pill_btn(
                    "fc-wrap".into(),
                    cat.t("changes.word_wrap").to_string(),
                    word_wrap,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_file_compare_word_wrap(cx)),
                ))
                .child(toggle_pill_btn(
                    "fc-ws".into(),
                    cat.t("changes.ignore_ws").to_string(),
                    ignore_ws,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_file_compare_ignore_ws(cx)),
                )),
        )
}
