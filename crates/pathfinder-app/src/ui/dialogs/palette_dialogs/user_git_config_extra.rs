use crate::state::{PathFinderApp, RepoSettingsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConfigEntry;

pub(super) fn render_global_extra_tab(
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
        RepoSettingsTab::Credentials => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(modal_field(
                t("repo_settings.cred_helper"),
                &app.modal_input_1,
                muted,
            ))
            .child(cfg_toggle(
                "gcfg-http-path",
                t("repo_settings.cred_http_path"),
                d.credential_use_http_path,
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.credential_use_http_path =
                        !a.global_config_draft.credential_use_http_path;
                    cx.notify();
                }),
            ))
            .into_any_element(),
        RepoSettingsTab::Signing => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(cfg_toggle(
                "gcfg-gpgsign",
                t("repo_settings.sign_all"),
                d.commit_gpg_sign,
                p,
                cx,
                Box::new(|a, cx| {
                    a.global_config_draft.commit_gpg_sign = !a.global_config_draft.commit_gpg_sign;
                    cx.notify();
                }),
            ))
            .child(modal_field(
                t("repo_settings.sign_key"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("repo_settings.gpg_program"),
                &app.modal_input_2,
                muted,
            ))
            .into_any_element(),
        RepoSettingsTab::Encoding => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(modal_field(
                t("repo_settings.text_encoding"),
                &app.modal_input_1,
                muted,
            ))
            .into_any_element(),
        RepoSettingsTab::TagGrouping => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(modal_field(
                t("repo_settings.tag_group_patterns"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("repo_settings.tag_single_patterns"),
                &app.modal_input_2,
                muted,
            ))
            .into_any_element(),
        _ => {
            let mut rows = div()
                .id("gcfg-raw-list")
                .max_h(px(180.0))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .font_family("Consolas")
                .text_xs();
            for e in entries.iter().take(80) {
                rows = rows.child(
                    div()
                        .text_color(fg)
                        .child(format!("{} = {}", e.key, e.value)),
                );
            }
            rows.into_any_element()
        }
    }
}

pub(super) type CfgClickFn = Box<dyn Fn(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

pub(super) fn cfg_toggle(
    id: &'static str,
    label: String,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_click: CfgClickFn,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);
    div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked { accent } else { border })
                .bg(if checked {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .text_color(color_to_hsla(p.accent_blue_fg))
                .child(if checked { "✓" } else { "" }),
        )
        .child(label)
}
