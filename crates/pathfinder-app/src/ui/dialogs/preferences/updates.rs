//! `Pathfinder Updates` preferences page.

use super::controls::pref_chk_row;
use super::controls::pref_section_heading;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::primary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let auto_chk = app.settings.updates.auto_check_on_startup;
    let pre = app.settings.updates.include_prereleases;

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_updates"), p))
        .child(div().text_color(muted).child(format!(
            "{}: https://github.com/{}/{}/releases",
            t("prefs.release_feed"),
            app.settings.updates.repo_owner,
            app.settings.updates.repo_name
        )))
        .child(pref_chk_row(
            "pr-upd-auto",
            t("prefs.auto_check_updates"),
            auto_chk,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.updates.auto_check_on_startup =
                    !a.settings.updates.auto_check_on_startup;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-upd-pre",
            t("prefs.include_prereleases"),
            pre,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.updates.include_prereleases = !a.settings.updates.include_prereleases;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().pt(px(4.0)).child(primary_btn(
            "pr-upd-now",
            t("prefs.check_updates_now"),
            p,
            cx,
            Box::new(|a, _, cx| a.check_for_updates_async(true, cx)),
        )))
        .into_any_element()
}
