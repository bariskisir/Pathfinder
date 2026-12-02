use super::controls::{pref_chk_row, pref_pill};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{DiffViewMode, PathFinderPalette};

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let split = app.settings.diff_mode == DiffViewMode::Split;
    let compact = app.settings.diff_compact;
    let word_wrap = app.settings.diff_word_wrap;
    let ws = app.settings.ignore_whitespace;
    let wl = app.settings.word_level_diff;
    let line_nums = app.settings.show_line_numbers;
    let ctx_lines = app.settings.diff_context_lines;
    let max_lines = app.settings.max_diff_lines;

    let mut ctx_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().text_color(muted).child(t("prefs.context_lines")));
    for n in [1u32, 3, 5, 10] {
        ctx_row = ctx_row.child(pref_pill(
            format!("pr-ctx-{n}"),
            format!("{n}"),
            ctx_lines == n,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.diff_context_lines = n;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ));
    }

    let mut mdl_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().text_color(muted).child(t("prefs.max_diff_lines")));
    for (lim, lbl) in [
        (1000usize, "1,000".to_string()),
        (4000, "4,000".to_string()),
        (10000, "10,000".to_string()),
        (0, t("prefs.unlimited")),
    ] {
        mdl_row = mdl_row.child(pref_pill(
            format!("pr-mdl-{lim}"),
            lbl,
            max_lines == lim,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.max_diff_lines = lim;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_chk_row(
            "pr-split",
            t("menu.view.split_diff"),
            split,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.toggle_diff_view_mode(
                    if split {
                        DiffViewMode::Unified
                    } else {
                        DiffViewMode::Split
                    },
                    cx,
                );
            }),
        ))
        .child(pref_chk_row(
            "pr-compact",
            t("prefs.diff_compact"),
            compact,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_diff_compact(cx)),
        ))
        .child(pref_chk_row(
            "pr-wrap",
            t("prefs.diff_word_wrap"),
            word_wrap,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_diff_word_wrap(cx)),
        ))
        .child(pref_chk_row(
            "pr-ws",
            t("prefs.ignore_whitespace"),
            ws,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_ignore_whitespace(cx)),
        ))
        .child(pref_chk_row(
            "pr-wl",
            t("prefs.word_level_diff"),
            wl,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.word_level_diff = !a.settings.word_level_diff;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(pref_chk_row(
            "pr-ln",
            t("prefs.show_line_numbers"),
            line_nums,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_line_numbers = !a.settings.show_line_numbers;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(ctx_row)
        .child(mdl_row)
        .into_any_element()
}
