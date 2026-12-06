use crate::state::{ActiveModal, PathFinderApp, PrefsTab, UpdateUiState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::icon_xs;
use gpui_kit::assets::IconName;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{APP_NAME, APP_VERSION};

/// Bottom status bar (branch, ahead/behind, file counters, Git status, language, theme, updates).
pub fn render_status_bar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let vw = f32::from(window.viewport_size().width);
    if vw > 0.0 {
        app.last_viewport_width = vw;
    }
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.status_bar_bg);
    let fg = color_to_hsla(p.status_bar_fg);
    let border = color_to_hsla(p.border);
    let remote_bg = color_to_hsla(p.status_bar_accent_bg);
    let remote_fg = color_to_hsla(p.status_bar_accent_fg);
    let warn_bg = color_to_hsla(p.status_bar_warning_bg);
    let warn_fg = color_to_hsla(p.status_bar_warning_fg);

    let (branch_text, counts_text, ahead_behind) = if let Some(tab) = app.active_tab() {
        let br = tab.status.branch.display_name();
        let ab = if tab.status.branch.ahead > 0 || tab.status.branch.behind > 0 {
            format!("↑{} ↓{}", tab.status.branch.ahead, tab.status.branch.behind)
        } else {
            String::new()
        };
        let (staged, modified, untracked, conflicts) = tab.status_counts;
        let counts = format!(
            "{staged} {} · {modified} {} · {untracked} {} · {conflicts} {}",
            cat.t("status.staged"),
            cat.t("status.modified"),
            cat.t("status.untracked"),
            cat.t("status.conflicts"),
        );
        (br, counts, ab)
    } else {
        (
            cat.t("status.no_repo").to_string(),
            String::new(),
            String::new(),
        )
    };

    let update_badge = match &app.update_state {
        UpdateUiState::Available(rel) => {
            Some(cat.tf("status.update_available", &[("version", &rel.version)]))
        }
        UpdateUiState::InstalledPendingRestart { version } => {
            Some(cat.tf("status.update_ready_restart", &[("version", version)]))
        }
        _ => None,
    };

    let git_missing = !app.git_installation.is_available();
    let git_missing_lbl = cat.t("status.git_missing_badge").to_string();
    let lang_badge = format!(
        "{} ({})",
        app.catalog.active_display_name(),
        app.catalog.active_code()
    );
    let resolved_theme = if app.palette.mode.is_dark() {
        cat.t("theme.dark")
    } else {
        cat.t("theme.light")
    };
    let theme_lbl = match app.settings.theme {
        pathfinder_core::ThemePreference::System => {
            format!("{} ({resolved_theme})", cat.t("theme.system"))
        }
        pathfinder_core::ThemePreference::Dark => cat.t("theme.dark").to_string(),
        pathfinder_core::ThemePreference::Light => cat.t("theme.light").to_string(),
    };
    let ver_lbl = format!("{APP_NAME} v{APP_VERSION}");

    div()
        .id("status-bar")
        .debug_selector(|| "status-bar".to_string())
        .min_h(gpui_kit::rems(1.5))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .bg(bg)
        .border_t_1()
        .border_color(border)
        .text_xs()
        .text_color(fg)
        .child(
            div()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .h_full()
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .bg(remote_bg)
                        .text_color(remote_fg)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(icon_xs(IconName::GitBranch, remote_fg))
                        .child(branch_text),
                )
                .when(!ahead_behind.is_empty(), |el| el.child(ahead_behind))
                .when(!counts_text.is_empty(), |el| el.child(counts_text)),
        )
        .child(
            div()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.0))
                .pr(px(10.0))
                .when(git_missing, |el| {
                    el.child(
                        div()
                            .id("sb-git-missing")
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(warn_bg)
                            .text_color(warn_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.modal = ActiveModal::GitMissing;
                                cx.notify();
                            }))
                            .child(git_missing_lbl),
                    )
                })
                .when_some(update_badge, |el, badge| {
                    el.child(
                        div()
                            .id("sb-update-badge")
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(remote_bg)
                            .text_color(remote_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.modal = ActiveModal::UpdaterDialog;
                                cx.notify();
                            }))
                            .child(badge),
                    )
                })
                .child(
                    div()
                        .id("sb-lang-btn")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.open_preferences_modal(PrefsTab::Appearance, w, cx);
                        }))
                        .child(lang_badge),
                )
                .child(
                    div()
                        .id("sb-theme-btn")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.open_preferences_modal(PrefsTab::Appearance, w, cx);
                        }))
                        .child(theme_lbl),
                )
                .child(
                    div()
                        .id("sb-about")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::AboutDialog;
                            cx.notify();
                        }))
                        .child(ver_lbl),
                ),
        )
}
