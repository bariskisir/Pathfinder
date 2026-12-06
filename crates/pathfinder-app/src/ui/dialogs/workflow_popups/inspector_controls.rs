use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, toggle_pill_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette};

/// Diff toolbar for Commit Details: Prev/Next Change, Split/Unified, Compact/Full File,
/// U1/U3/U5/U10 context pills, Word Wrap, and Ignore Whitespace.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_inspector_diff_controls(
    total_changes: usize,
    active_change_idx: usize,
    diff_mode: DiffViewMode,
    diff_compact: bool,
    ctx_lines: u32,
    word_wrap: bool,
    ignore_ws: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let counter = if total_changes == 0 {
        cat.t("compare.no_changes").to_string()
    } else {
        let cur_s = (active_change_idx + 1).to_string();
        let tot_s = total_changes.to_string();
        cat.tf(
            "compare.change_counter",
            &[("cur", &cur_s), ("total", &tot_s)],
        )
    };

    let mut ctx_pills = div().flex().items_center().gap(px(3.0));
    for n in [1u32, 3, 5, 10] {
        let on = ctx_lines == n;
        ctx_pills = ctx_pills.child(pill_btn(
            SharedString::from(format!("ci-ctx-{n}")),
            format!("U{n}"),
            if on { accent } else { widget_bg },
            if on { accent_fg } else { muted },
            cx.listener(move |this, _, _, cx| this.set_diff_context_lines(n, cx)),
        ));
    }

    div()
        .w_full()
        .px(px(8.0))
        .py(px(4.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .id("ci-change-counter")
                        .debug_selector(|| "ci-change-counter".to_string())
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(widget_bg)
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(if total_changes > 0 { accent } else { muted })
                        .whitespace_nowrap()
                        .child(counter),
                )
                .child(pill_btn(
                    "ci-prev-change".into(),
                    format!("▲ {}", cat.t("compare.prev_change")),
                    widget_bg,
                    if total_changes > 0 { fg } else { muted },
                    cx.listener(|this, _, _, cx| this.navigate_commit_diff_change(-1, cx)),
                ))
                .child(pill_btn(
                    "ci-next-change".into(),
                    format!("▼ {}", cat.t("compare.next_change")),
                    widget_bg,
                    if total_changes > 0 { fg } else { muted },
                    cx.listener(|this, _, _, cx| this.navigate_commit_diff_change(1, cx)),
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(4.0))
                .child(toggle_pill_btn(
                    "ci-diff-mode".into(),
                    if diff_mode == DiffViewMode::Split {
                        cat.t("changes.split").to_string()
                    } else {
                        cat.t("changes.unified").to_string()
                    },
                    diff_mode == DiffViewMode::Split,
                    p,
                    cx.listener(move |this, _, _, cx| {
                        let next = if diff_mode == DiffViewMode::Split {
                            DiffViewMode::Unified
                        } else {
                            DiffViewMode::Split
                        };
                        this.toggle_diff_view_mode(next, cx);
                    }),
                ))
                .child(toggle_pill_btn(
                    "ci-diff-compact".into(),
                    if diff_compact {
                        cat.t("changes.compact").to_string()
                    } else {
                        cat.t("changes.full_file").to_string()
                    },
                    diff_compact,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_diff_compact(cx)),
                ))
                .when(diff_compact, |el| el.child(ctx_pills))
                .child(toggle_pill_btn(
                    "ci-diff-wrap".into(),
                    cat.t("changes.word_wrap").to_string(),
                    word_wrap,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_diff_word_wrap(cx)),
                ))
                .child(toggle_pill_btn(
                    "ci-diff-ws".into(),
                    cat.t("changes.ignore_ws").to_string(),
                    ignore_ws,
                    p,
                    cx.listener(|this, _, _, cx| this.toggle_ignore_whitespace(cx)),
                )),
        )
}
