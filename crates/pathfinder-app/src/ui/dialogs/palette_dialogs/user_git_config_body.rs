use super::user_git_config_extra::{cfg_toggle, render_global_extra_tab};
use crate::state::{PathFinderApp, RepoSettingsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConfigEntry;

pub(super) fn render_global_tab_body(
    app: &PathFinderApp,
    active: RepoSettingsTab,
    entries: &[ConfigEntry],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let t = |k: &str| app.catalog.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let d = &app.global_config_draft;

    match active {
        RepoSettingsTab::User => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(modal_field(
                t("repo_settings.full_name"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("repo_settings.git_email"),
                &app.modal_input_2,
                muted,
            ))
            .into_any_element(),
        RepoSettingsTab::FetchPull => div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(cfg_toggle(
                "gcfg-rebase",
                t("repo_settings.pull_rebase"),
                d.pull_rebase,
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.pull_rebase = !a.global_config_draft.pull_rebase;
                    cx.notify();
                }),
            ))
            .child(cfg_toggle(
                "gcfg-prune",
                t("repo_settings.fetch_prune"),
                d.fetch_prune,
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.fetch_prune = !a.global_config_draft.fetch_prune;
                    cx.notify();
                }),
            ))
            .child(cfg_toggle(
                "gcfg-sub-upd",
                t("repo_settings.sub_update"),
                d.update_registered_submodules,
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.update_registered_submodules =
                        !a.global_config_draft.update_registered_submodules;
                    cx.notify();
                }),
            ))
            .into_any_element(),
        RepoSettingsTab::Push => div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .text_xs()
            .text_color(fg)
            .child(
                div()
                    .text_color(muted)
                    .child(t("repo_settings.push_submodules")),
            )
            .child(cfg_toggle(
                "gcfg-push-check",
                t("repo_settings.push_sub_abort"),
                d.push_submodules == "check",
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.push_submodules = "check".into();
                    cx.notify();
                }),
            ))
            .child(cfg_toggle(
                "gcfg-push-demand",
                t("repo_settings.push_sub_first"),
                d.push_submodules == "on-demand",
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.push_submodules = "on-demand".into();
                    cx.notify();
                }),
            ))
            .child(cfg_toggle(
                "gcfg-push-no",
                t("repo_settings.push_sub_ignore"),
                d.push_submodules == "no",
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.push_submodules = "no".into();
                    cx.notify();
                }),
            ))
            .into_any_element(),
        _ => render_global_extra_tab(app, active, entries, p, cx),
    }
}
