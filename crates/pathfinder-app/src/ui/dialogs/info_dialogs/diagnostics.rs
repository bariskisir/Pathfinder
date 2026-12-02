use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::primary_btn;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{APP_NAME, APP_VERSION, PathFinderPalette};

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);

    let locales_dir = app
        .catalog
        .locale_directory()
        .map(|d| d.display().to_string())
        .unwrap_or_else(|| t("prefs.locales_builtin"));
    let theme_mode = match app.settings.theme {
        pathfinder_core::ThemePreference::System => t("theme.system"),
        pathfinder_core::ThemePreference::Dark => t("theme.dark"),
        pathfinder_core::ThemePreference::Light => t("theme.light"),
    };
    let resolved_theme = if app.palette.mode.is_dark() {
        t("theme.dark")
    } else {
        t("theme.light")
    };
    let info_row = |label: String, val: String| {
        div()
            .px(px(8.0))
            .py(px(5.0))
            .rounded(px(4.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .text_xs()
            .child(div().text_color(muted).child(label))
            .child(
                div()
                    .font_family("Consolas")
                    .text_color(fg)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(val),
            )
    };

    (
        t("dialog.diagnostics_title"),
        580.0,
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(info_row(
                t("about.version"),
                format!("{APP_NAME} v{APP_VERSION}"),
            ))
            .child(info_row(
                t("about.platform"),
                format!("{:?}", pathfinder_core::current_platform()),
            ))
            .child(info_row(
                t("about.git_path"),
                app.runner.git_executable().display().to_string(),
            ))
            .child(info_row(t("about.git_version"), app.git_version.clone()))
            .child(info_row(
                t("about.language"),
                format!(
                    "{} ({}) · {locales_dir}",
                    app.catalog.active_display_name(),
                    app.catalog.active_code(),
                ),
            ))
            .child(info_row(
                t("diag.settings_file"),
                app.settings_path.display().to_string(),
            ))
            .child(info_row(
                t("diag.theme_mode"),
                format!("{theme_mode} → {resolved_theme}"),
            ))
            .child(info_row(
                t("diag.update_source"),
                format!(
                    "https://github.com/{}/{}",
                    app.settings.updates.repo_owner, app.settings.updates.repo_name
                ),
            ))
            .child(div().mt(px(8.0)).flex().justify_end().child(primary_btn(
                "m-diag-ok",
                t("common.close"),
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
