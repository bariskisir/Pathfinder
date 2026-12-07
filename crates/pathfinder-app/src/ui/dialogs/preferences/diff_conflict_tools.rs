//! `Diff Tools` and `Conflict Solvers` preferences pages.

use super::controls::pref_chk_row;
use super::controls::pref_section_heading;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;

pub(super) fn render_diff_tools(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let mut tbl = div()
        .w_full()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(24.0))
                .px(px(8.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_between()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(muted)
                .child("File Pattern")
                .child("Tool"),
        );

    if app.settings.diff_tools.is_empty() {
        tbl = tbl.child(
            div()
                .h(px(26.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .justify_between()
                .child(div().font_family("Consolas").child("*"))
                .child(div().text_color(muted).child("Built-in File Compare")),
        );
    } else {
        for rule in &app.settings.diff_tools {
            tbl = tbl.child(
                div()
                    .h(px(26.0))
                    .px(px(8.0))
                    .border_t_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().font_family("Consolas").child(rule.pattern.clone()))
                    .child(div().text_color(muted).child(if rule.builtin {
                        "Built-in File Compare".to_string()
                    } else {
                        rule.command.clone()
                    })),
            );
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_diff_tools"), p))
        .child(tbl)
        .child(pref_chk_row(
            "pr-dt-wt",
            t("prefs.compare_wt_when_staged"),
            app.settings.compare_with_wt_when_staged,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.compare_with_wt_when_staged = !a.settings.compare_with_wt_when_staged;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .into_any_element()
}

pub(super) fn render_conflict_solvers(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_conflict_solvers"), p))
        .child(
            div()
                .w_full()
                .border_1()
                .border_color(border)
                .rounded(px(4.0))
                .child(
                    div()
                        .h(px(26.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_family("Consolas").child("*"))
                        .child(
                            div()
                                .text_color(muted)
                                .child("Built-in 3-Way Conflict Solver"),
                        ),
                ),
        )
        .child(pref_chk_row(
            "pr-cs-ext-dlg",
            t("prefs.show_resolve_dialog_ext"),
            app.settings.show_resolve_dialog_external,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_resolve_dialog_external = !a.settings.show_resolve_dialog_external;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .into_any_element()
}
