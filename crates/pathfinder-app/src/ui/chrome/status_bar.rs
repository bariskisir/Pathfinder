//! Segmented desktop bottom status bar (`Ready` / active status on left, subtle
//! vertical dividers for branch, file counts, update badge, language, theme, and version).

use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::state::PrefsTab;
use crate::state::UpdateUiState;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::icon_xs;
use gpui_kit::Context;
use gpui_kit::Hsla;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::Window;
use gpui_kit::assets::IconName;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use pathfinder_core::APP_NAME;
use pathfinder_core::APP_VERSION;
use pathfinder_core::ThemePreference;

fn status_sep(border: Hsla) -> impl IntoElement {
    div().w(px(1.0)).h(px(13.0)).bg(border)
}

/// Bottom status bar matching clean segmented desktop chrome.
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
    let bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let remote_bg = color_to_hsla(p.status_bar_accent_bg);
    let remote_fg = color_to_hsla(p.status_bar_accent_fg);
    let warn_bg = color_to_hsla(p.status_bar_warning_bg);
    let warn_fg = color_to_hsla(p.status_bar_warning_fg);

    let left_status = app
        .busy_label
        .clone()
        .unwrap_or_else(|| cat.t("status.ready").to_string());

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
        UpdateUiState::Idle
        | UpdateUiState::Checking
        | UpdateUiState::UpToDate { .. }
        | UpdateUiState::Installing
        | UpdateUiState::Error(_) => None,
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
        ThemePreference::System => format!("{} ({resolved_theme})", cat.t("theme.system")),
        ThemePreference::Dark => cat.t("theme.dark").to_string(),
        ThemePreference::Light => cat.t("theme.light").to_string(),
    };
    let ver_lbl = format!("{APP_NAME} v{APP_VERSION}");

    div()
        .id("status-bar")
        .debug_selector(|| "status-bar".to_string())
        .min_h(gpui_kit::rems(1.45))
        .w_full()
        .px(px(8.0))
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
                .gap(px(8.0))
                .child(div().text_color(fg).child(left_status))
                .child(status_sep(border))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_color(muted)
                        .child(icon_xs(IconName::GitBranch, muted))
                        .child(branch_text),
                )
                .when(!ahead_behind.is_empty(), |el| {
                    el.child(div().text_color(muted).child(ahead_behind))
                })
                .when(!counts_text.is_empty(), |el| {
                    el.child(status_sep(border))
                        .child(div().text_color(muted).child(counts_text))
                }),
        )
        .child(
            div()
                .h_full()
                .flex()
                .items_center()
                .gap(px(8.0))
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
                .child(status_sep(border))
                .child(
                    div()
                        .id("sb-lang-btn")
                        .cursor_pointer()
                        .text_color(muted)
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.open_preferences_modal(PrefsTab::Appearance, w, cx);
                        }))
                        .child(lang_badge),
                )
                .child(status_sep(border))
                .child(
                    div()
                        .id("sb-theme-btn")
                        .cursor_pointer()
                        .text_color(muted)
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.open_preferences_modal(PrefsTab::Appearance, w, cx);
                        }))
                        .child(theme_lbl),
                )
                .child(status_sep(border))
                .child(
                    div()
                        .id("sb-about")
                        .cursor_pointer()
                        .text_color(muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::AboutDialog;
                            cx.notify();
                        }))
                        .child(ver_lbl),
                ),
        )
}
