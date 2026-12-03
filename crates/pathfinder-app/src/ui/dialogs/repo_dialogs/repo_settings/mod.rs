mod controls;
mod tab_cred_sign;
mod tab_enc_tags;
mod tab_raw;
mod tabs_primary;

use crate::state::{ActiveModal, PathFinderApp, RepoSettingsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConfigEntry;

pub(in crate::ui::dialogs::repo_dialogs) fn render_repo_settings(
    app: &mut PathFinderApp,
    entries: Vec<ConfigEntry>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let active_tab = app.repo_settings_tab;
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let panel = color_to_hsla(p.panel_bg);
    let editor_bg = color_to_hsla(p.editor_bg);

    let mut tab_strip = div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_end()
        .gap(px(2.0))
        .border_b_1()
        .border_color(border);

    for tab in RepoSettingsTab::ALL {
        let on = tab == active_tab;
        let tab_id = format!("rs-tab-{tab:?}");
        let dbg_id = tab_id.clone();
        tab_strip = tab_strip.child(
            div()
                .id(SharedString::from(tab_id))
                .debug_selector(move || dbg_id.clone())
                .px(px(10.0))
                .py(px(6.0))
                .rounded_t(px(4.0))
                .border_t_1()
                .border_x_1()
                .border_color(if on {
                    border
                } else {
                    gpui_kit::transparent_black()
                })
                .bg(if on {
                    editor_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_xs()
                .font_weight(if on {
                    gpui_kit::FontWeight::SEMIBOLD
                } else {
                    gpui_kit::FontWeight::NORMAL
                })
                .text_color(if on { accent } else { fg })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.switch_repo_settings_tab(tab, w, cx);
                }))
                .child(cat.t(tab.i18n_key()).to_string()),
        );
    }

    let tab_body = match active_tab {
        RepoSettingsTab::User => tabs_primary::render_user_tab(app, p, &cat, cx),
        RepoSettingsTab::FetchPull => tabs_primary::render_fetch_pull_tab(app, p, &cat, cx),
        RepoSettingsTab::Push => tabs_primary::render_push_tab(app, p, &cat, cx),
        RepoSettingsTab::Credentials => tab_cred_sign::render_credentials_tab(app, p, &cat, cx),
        RepoSettingsTab::Signing => tab_cred_sign::render_signing_tab(app, p, &cat, cx),
        RepoSettingsTab::Encoding => tab_enc_tags::render_encoding_tab(app, p, &cat, cx),
        RepoSettingsTab::TagGrouping => tab_enc_tags::render_tag_grouping_tab(app, p, &cat),
        RepoSettingsTab::RawConfig => tab_raw::render_raw_config_tab(app, &entries, p, &cat, cx),
    };

    let footer = div()
        .w_full()
        .pt(px(6.0))
        .flex()
        .justify_end()
        .gap(px(8.0))
        .child(primary_btn(
            "rs-ok",
            cat.t("common.ok").to_string(),
            p,
            cx,
            Box::new(|a, _, cx| a.save_repo_settings_draft_async(cx)),
        ))
        .child(secondary_btn(
            "m-cancel",
            cat.t("common.cancel").to_string(),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::None;
                cx.notify();
            }),
        ));

    (
        cat.t("dialog.repo_settings_title").to_string(),
        680.0,
        div()
            .id("repo-settings-modal")
            .debug_selector(|| "repo-settings-modal".to_string())
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(cat.t("repo_settings.heading").to_string()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(cat.t("repo_settings.subtitle").to_string()),
                    ),
            )
            .child(tab_strip)
            .child(
                div()
                    .w_full()
                    .min_h(px(230.0))
                    .p(px(12.0))
                    .rounded_b(px(4.0))
                    .bg(panel)
                    .border_b_1()
                    .border_x_1()
                    .border_color(border)
                    .child(tab_body),
            )
            .child(footer)
            .into_any_element(),
    )
}
