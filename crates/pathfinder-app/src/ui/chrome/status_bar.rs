//! Segmented desktop bottom status bar (`Ready` / active status on left, subtle
//! vertical dividers for branch, file counts, update badge, language, theme, and version).

use crate::assets::PathfinderIcon;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::state::PrefsTab;
use crate::state::UpdateUiState;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::pf_icon;
use gpui_kit::Context;
use gpui_kit::Hsla;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::Window;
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

    let out_fg = color_to_hsla(p.outgoing_fg);
    let in_fg = color_to_hsla(p.incoming_fg);
    let err_fg = color_to_hsla(p.error_fg);

    let is_busy = app.busy_label.is_some();
    let left_status = app
        .busy_label
        .clone()
        .unwrap_or_else(|| cat.t("status.ready").to_string());

    let (branch_text, counts_text, ahead, behind, repo_label, repo_icon) =
        if let Some(tab) = app.active_tab() {
            let br = tab.status.branch.display_name();
            let (staged, modified, untracked, conflicts) = tab.status_counts;
            let counts = format!(
                "{staged} {} · {modified} {} · {untracked} {} · {conflicts} {}",
                cat.t("status.staged"),
                cat.t("status.modified"),
                cat.t("status.untracked"),
                cat.t("status.conflicts"),
            );
            let remote_url = tab
                .remotes
                .iter()
                .find(|r| r.name == "origin")
                .or_else(|| tab.remotes.first())
                .map(|r| r.fetch_url.as_str());
            let r_icon = PathfinderIcon::for_remote_url(remote_url);
            let r_name = tab
                .repo
                .root()
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            (
                br,
                counts,
                tab.status.branch.ahead,
                tab.status.branch.behind,
                r_name,
                Some(r_icon),
            )
        } else {
            (
                cat.t("status.no_repo").to_string(),
                String::new(),
                0,
                0,
                String::new(),
                None,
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
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .child(div().text_color(fg).child(left_status))
                        .when(is_busy, |el| {
                            el.child(
                                div()
                                    .id("sb-cancel-busy")
                                    .px(px(3.0))
                                    .py(px(1.0))
                                    .rounded(px(3.0))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.busy_label = None;
                                        cx.notify();
                                    }))
                                    .child(pf_icon(PathfinderIcon::Cancel, 12.0, err_fg)),
                            )
                        }),
                )
                .when_some(repo_icon, |el, r_icon| {
                    el.child(status_sep(border)).child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .text_color(muted)
                            .child(pf_icon(r_icon, 12.0, muted))
                            .child(repo_label),
                    )
                })
                .child(status_sep(border))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_color(muted)
                        .child(pf_icon(PathfinderIcon::Branch, 12.0, muted))
                        .child(branch_text),
                )
                .when(ahead > 0, |el| {
                    el.child(div().text_color(out_fg).child(format!("↑{ahead}")))
                })
                .when(behind > 0, |el| {
                    el.child(div().text_color(in_fg).child(format!("↓{behind}")))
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
