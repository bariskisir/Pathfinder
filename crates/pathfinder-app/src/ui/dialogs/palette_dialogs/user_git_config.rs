use super::user_git_config_body::render_global_tab_body;
use crate::state::{ActiveModal, PathFinderApp, RepoSettingsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{ConfigEntry, GitRepository};

pub fn render_global_config_panel(
    app: &PathFinderApp,
    entries: &[ConfigEntry],
    p: &PathFinderPalette,
    close_on_save: bool,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let active = app.global_config_tab;

    let tabs = [
        (RepoSettingsTab::User, t("repo_settings.tab_user")),
        (
            RepoSettingsTab::FetchPull,
            t("repo_settings.tab_fetch_pull"),
        ),
        (RepoSettingsTab::Push, t("repo_settings.tab_push")),
        (
            RepoSettingsTab::Credentials,
            t("repo_settings.tab_credentials"),
        ),
        (RepoSettingsTab::Signing, t("repo_settings.tab_signing")),
        (RepoSettingsTab::Encoding, t("repo_settings.tab_encoding")),
        (
            RepoSettingsTab::TagGrouping,
            t("repo_settings.tab_tag_grouping"),
        ),
        (
            RepoSettingsTab::RawConfig,
            t("repo_settings.tab_git_config"),
        ),
    ];

    let mut strip = div()
        .flex()
        .flex_wrap()
        .gap(px(4.0))
        .pb(px(6.0))
        .border_b_1()
        .border_color(border);

    for (tab, label) in tabs {
        let on = tab == active;
        strip = strip.child(
            div()
                .id(SharedString::from(format!("gcfg-tab-{tab:?}")))
                .debug_selector(move || format!("gcfg-tab-{tab:?}"))
                .px(px(7.0))
                .py(px(3.5))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_xs()
                .bg(if on {
                    accent
                } else {
                    color_to_hsla(p.widget_bg)
                })
                .text_color(if on { accent_fg } else { fg })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.switch_global_config_tab(tab, w, cx);
                }))
                .child(label),
        );
    }

    let body = render_global_tab_body(app, active, entries, p, cx);
    let cfg_path = GitRepository::user_config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "~/.gitconfig".to_string());

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(strip)
        .child(body)
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(format!("{}: {cfg_path}", t("prefs.user_config_file"))),
        )
        .child(div().flex().justify_end().gap(px(8.0)).child(primary_btn(
            "gcfg-save",
            t("common.save"),
            p,
            cx,
            Box::new(move |a, _, cx| a.save_global_config_draft_async(close_on_save, cx)),
        )))
        .into_any_element()
}

pub(super) fn render_modal(
    app: &PathFinderApp,
    entries: &[ConfigEntry],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let t = |k: &str| app.catalog.t(k).to_string();
    (
        t("dialog.user_git_config_title"),
        640.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(render_global_config_panel(app, entries, p, true, cx))
            .child(div().flex().justify_end().child(secondary_btn(
                "gcfg-cancel",
                t("common.cancel"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
