use super::controls::pref_chk_row;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_filters_and_reset(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let border = color_to_hsla(p.border);
    let ff = app.settings.file_filters.clone();
    let confirm_disc = app.settings.confirm_before_discard;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.filters_heading")),
        )
        .child(pref_chk_row(
            "pr-ff-unch",
            t("menu.view.show_unchanged"),
            ff.show_unchanged,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.show_unchanged = !a.settings.file_filters.show_unchanged;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(pref_chk_row(
            "pr-ff-untr",
            t("files.untracked"),
            ff.show_untracked,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.show_untracked = !a.settings.file_filters.show_untracked;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-ff-ign",
            t("menu.view.show_ignored"),
            ff.show_ignored,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.show_ignored = !a.settings.file_filters.show_ignored;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(pref_chk_row(
            "pr-ff-rec",
            t("files.recursive"),
            ff.recursive_subdirectories,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.recursive_subdirectories =
                    !a.settings.file_filters.recursive_subdirectories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(pref_chk_row(
            "pr-confirm-disc",
            t("prefs.confirm_discard"),
            confirm_disc,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.confirm_before_discard = !a.settings.confirm_before_discard;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().mt(px(4.0)).child(secondary_btn(
            "pr-reset-layout",
            t("menu.view.reset_layout"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.reset_layout();
                a.persist_settings();
                cx.notify();
            }),
        )))
}
