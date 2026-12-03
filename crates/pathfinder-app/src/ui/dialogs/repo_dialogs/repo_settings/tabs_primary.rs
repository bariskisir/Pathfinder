use super::controls::{rs_check_row, rs_radio_row};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_user_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let warn = color_to_hsla(p.error_fg);
    let cur_name = app.modal_input_1.read(cx).value().trim().to_string();
    let cur_email = app.modal_input_2.read(cx).value().trim().to_string();
    let name_warn = cur_name
        .is_empty()
        .then(|| cat.t("repo_settings.warn_empty_name").to_string());
    let email_warn = (!cur_email.is_empty() && !cur_email.contains('@'))
        .then(|| cat.t("repo_settings.warn_invalid_email").to_string());

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(modal_field(
            cat.t("repo_settings.full_name").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(modal_field(
            cat.t("repo_settings.git_email").to_string(),
            &app.modal_input_2,
            muted,
        ))
        .when_some(name_warn, |el, msg| {
            el.child(div().text_xs().text_color(warn).child(msg))
        })
        .when_some(email_warn, |el, msg| {
            el.child(div().text_xs().text_color(warn).child(msg))
        })
        .into_any_element()
}

pub(super) fn render_fetch_pull_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let d = &app.repo_settings_draft;
    let rebase = d.pull_rebase;
    let prune = d.fetch_prune;
    let sub_fetch = d.fetch_recurse_submodules_always;
    let sub_upd = d.update_registered_submodules;
    let sub_init = d.initialize_new_submodules;

    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(rs_radio_row(
            "rs-pull-merge",
            cat.t("repo_settings.pull_merge").to_string(),
            !rebase,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.pull_rebase = false;
                cx.notify();
            },
        ))
        .child(rs_radio_row(
            "rs-pull-rebase",
            cat.t("repo_settings.pull_rebase").to_string(),
            rebase,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.pull_rebase = true;
                cx.notify();
            },
        ))
        .child(div().h(px(6.0)))
        .child(rs_check_row(
            "rs-fetch-prune",
            cat.t("repo_settings.fetch_prune").to_string(),
            prune,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.fetch_prune = !this.repo_settings_draft.fetch_prune;
                cx.notify();
            },
        ))
        .child(div().h(px(6.0)))
        .child(rs_check_row(
            "rs-sub-fetch",
            cat.t("repo_settings.sub_always_fetch").to_string(),
            sub_fetch,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.fetch_recurse_submodules_always =
                    !this.repo_settings_draft.fetch_recurse_submodules_always;
                cx.notify();
            },
        ))
        .child(rs_check_row(
            "rs-sub-update",
            cat.t("repo_settings.sub_update").to_string(),
            sub_upd,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.update_registered_submodules =
                    !this.repo_settings_draft.update_registered_submodules;
                cx.notify();
            },
        ))
        .child(rs_check_row(
            "rs-sub-init",
            cat.t("repo_settings.sub_init_new").to_string(),
            sub_init,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.initialize_new_submodules =
                    !this.repo_settings_draft.initialize_new_submodules;
                cx.notify();
            },
        ))
        .into_any_element()
}

pub(super) fn render_push_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let cur = app.repo_settings_draft.push_submodules.as_str();

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.t("repo_settings.push_submodules").to_string()),
        )
        .child(rs_radio_row(
            "rs-push-sub-ignore",
            cat.t("repo_settings.push_sub_ignore").to_string(),
            cur == "no",
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.push_submodules = "no".to_string();
                cx.notify();
            },
        ))
        .child(rs_radio_row(
            "rs-push-sub-abort",
            cat.t("repo_settings.push_sub_abort").to_string(),
            cur == "check",
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.push_submodules = "check".to_string();
                cx.notify();
            },
        ))
        .child(rs_radio_row(
            "rs-push-sub-first",
            cat.t("repo_settings.push_sub_first").to_string(),
            cur == "on-demand",
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.push_submodules = "on-demand".to_string();
                cx.notify();
            },
        ))
        .child(
            div()
                .pt(px(4.0))
                .text_xs()
                .text_color(muted)
                .child(cat.t("repo_settings.push_sub_note").to_string()),
        )
        .into_any_element()
}
