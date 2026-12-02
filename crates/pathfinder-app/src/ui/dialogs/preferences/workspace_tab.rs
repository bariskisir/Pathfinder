use super::controls::pref_chk_row;
use super::workspace_filters::render_filters_and_reset;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let pv = app.settings.pane_visibility.clone();

    div()
        .id("prefs-ws-body")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .text_xs()
        .text_color(fg)
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.panes_heading")),
        )
        .child(pref_chk_row(
            "pr-pv-repos",
            t("menu.view.pane_repos"),
            pv.repositories,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.repositories = !a.settings.pane_visibility.repositories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-br",
            t("menu.view.pane_branches"),
            pv.branches,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.branches = !a.settings.pane_visibility.branches;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-files",
            t("menu.view.pane_files"),
            pv.files,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.files = !a.settings.pane_visibility.files;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-chg",
            t("menu.view.pane_changes"),
            pv.changes,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.changes = !a.settings.pane_visibility.changes;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-cmt",
            t("menu.view.pane_commit"),
            pv.commit,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.commit = !a.settings.pane_visibility.commit;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-jrn",
            t("menu.view.pane_journal"),
            pv.journal,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.journal = !a.settings.pane_visibility.journal;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-out",
            t("menu.view.pane_output"),
            pv.output,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_output_pane(cx)),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(render_filters_and_reset(app, p, cx))
        .into_any_element()
}
