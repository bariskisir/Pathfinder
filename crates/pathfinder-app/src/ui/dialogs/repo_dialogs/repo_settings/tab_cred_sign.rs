use super::controls::{rs_check_row, rs_chip_row};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_credentials_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let cur_helper = app.modal_input_1.read(cx).value().trim().to_string();
    let enabled = !cur_helper.is_empty();
    let use_http = app.repo_settings_draft.credential_use_http_path;

    let presets = [
        ("manager", "manager".to_string()),
        ("store", "store".to_string()),
        ("cache", "cache".to_string()),
        ("", cat.t("repo_settings.eol_default").to_string()),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(rs_check_row(
            "rs-cred-enable",
            cat.t("repo_settings.cred_enable").to_string(),
            enabled,
            p,
            cx,
            move |this, w, cx| {
                let next = if enabled { "" } else { "manager" };
                this.repo_settings_draft.credential_helper = next.to_string();
                this.modal_input_1
                    .update(cx, |s, cx| s.set_value(next, w, cx));
                cx.notify();
            },
        ))
        .child(modal_field(
            cat.t("repo_settings.cred_helper").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(rs_chip_row(
            "rs-cred-preset",
            &presets,
            &cur_helper,
            p,
            cx,
            |this, val, w, cx| {
                this.repo_settings_draft.credential_helper = val.to_string();
                this.modal_input_1
                    .update(cx, |s, cx| s.set_value(val, w, cx));
                cx.notify();
            },
        ))
        .child(rs_check_row(
            "rs-cred-http-path",
            cat.t("repo_settings.cred_http_path").to_string(),
            use_http,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.credential_use_http_path =
                    !this.repo_settings_draft.credential_use_http_path;
                cx.notify();
            },
        ))
        .into_any_element()
}

pub(super) fn render_signing_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let sign_all = app.repo_settings_draft.commit_gpg_sign;
    let fmt = app.repo_settings_draft.gpg_format.clone();
    let formats = [
        ("openpgp", "OpenPGP".to_string()),
        ("ssh", "SSH".to_string()),
        ("x509", "X.509".to_string()),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(rs_check_row(
            "rs-sign-all",
            cat.t("repo_settings.sign_all").to_string(),
            sign_all,
            p,
            cx,
            |this, _, cx| {
                this.repo_settings_draft.commit_gpg_sign =
                    !this.repo_settings_draft.commit_gpg_sign;
                cx.notify();
            },
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(cat.t("repo_settings.sign_format").to_string()),
                )
                .child(rs_chip_row(
                    "rs-sign-fmt",
                    &formats,
                    &fmt,
                    p,
                    cx,
                    |this, val, _, cx| {
                        this.repo_settings_draft.gpg_format = val.to_string();
                        cx.notify();
                    },
                )),
        )
        .child(modal_field(
            cat.t("repo_settings.sign_key").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(modal_field(
            cat.t("repo_settings.gpg_program").to_string(),
            &app.modal_input_2,
            muted,
        ))
        .into_any_element()
}
