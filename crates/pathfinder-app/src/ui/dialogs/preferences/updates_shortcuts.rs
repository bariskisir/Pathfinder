use super::controls::pref_chk_row;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::primary_btn;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{PathFinderPalette, ShortcutRegistry};

pub(super) fn render_updates(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let auto_chk = app.settings.updates.auto_check_on_startup;
    let pre = app.settings.updates.include_prereleases;

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(format!(
            "{}: https://github.com/{}/{}/releases",
            t("prefs.release_feed"),
            app.settings.updates.repo_owner,
            app.settings.updates.repo_name
        ))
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
        .child(primary_btn(
            "pr-upd-now",
            t("prefs.check_updates_now"),
            p,
            cx,
            Box::new(|a, _, cx| a.check_for_updates_async(true, cx)),
        ))
        .into_any_element()
}

pub(super) fn render_shortcuts(p: &PathFinderPalette) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);

    let mut list = div()
        .id("pr-sc-list")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(3.0));
    for sc in ShortcutRegistry::all() {
        list = list.child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(3.0))
                .bg(sidebar_bg)
                .flex()
                .justify_between()
                .text_xs()
                .child(div().text_color(fg).child(format!(
                    "[{}] {}",
                    sc.category.label(),
                    sc.label
                )))
                .child(
                    div()
                        .font_family("Consolas")
                        .text_color(accent)
                        .child(sc.display()),
                ),
        );
    }
    list.into_any_element()
}
