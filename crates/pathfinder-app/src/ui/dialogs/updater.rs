use crate::state::{ActiveModal, PathFinderApp, UpdateUiState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{APP_VERSION, PathFinderPalette};
use pathfinder_updater::TargetPlatform;

pub fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let state = app.update_state.clone();
    let repo_url = format!(
        "https://github.com/{}/{}",
        app.settings.updates.repo_owner, app.settings.updates.repo_name
    );
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(cat.tf("updater.current_version", &[("version", APP_VERSION)]))
        .child(cat.tf("updater.repository", &[("url", &repo_url)]));

    match state {
        UpdateUiState::Idle => {
            col = col.child(primary_btn(
                "upd-chk",
                t("updater.check_btn"),
                p,
                cx,
                Box::new(|a, _, cx| a.check_for_updates_async(true, cx)),
            ));
        }
        UpdateUiState::Checking => {
            col = col.child(div().text_color(muted).child(t("updater.checking")));
        }
        UpdateUiState::UpToDate { latest, .. } => {
            col = col.child(
                div()
                    .text_color(ok_fg)
                    .child(cat.tf("updater.up_to_date", &[("version", &latest)])),
            );
        }
        UpdateUiState::Available(rel) => {
            let rel_inst = rel.clone();
            let supports_auto = TargetPlatform::current().supports_auto_update();
            col = col
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.accent_blue))
                        .child(cat.tf("updater.available", &[("version", &rel.version)])),
                )
                .child(
                    div()
                        .id("upd-notes")
                        .max_h(px(180.0))
                        .overflow_y_scrollbar()
                        .p(px(8.0))
                        .rounded(px(f32::from(p.control_radius_px)))
                        .bg(color_to_hsla(p.sidebar_bg))
                        .border_1()
                        .border_color(border)
                        .text_color(muted)
                        .whitespace_normal()
                        .child(if rel.release_notes.trim().is_empty() {
                            t("updater.no_notes")
                        } else {
                            rel.release_notes
                        }),
                );
            if !supports_auto {
                col = col.child(
                    div()
                        .w_full()
                        .whitespace_normal()
                        .text_color(muted)
                        .child(t("updater.manual_download_hint")),
                );
            }
            col = col.child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "upd-later",
                        t("updater.later"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(if supports_auto {
                        primary_btn(
                            "upd-install",
                            t("updater.install_btn"),
                            p,
                            cx,
                            Box::new(move |a, _, cx| a.install_update_async(rel_inst.clone(), cx)),
                        )
                    } else {
                        primary_btn(
                            "upd-open-releases",
                            t("updater.open_releases_btn"),
                            p,
                            cx,
                            Box::new(move |a, _, cx| a.open_release_page(&rel_inst, cx)),
                        )
                    }),
            );
        }
        UpdateUiState::Installing => {
            col = col.child(div().text_color(muted).child(t("updater.installing")));
        }
        UpdateUiState::InstalledPendingRestart { version } => {
            col = col.child(
                div()
                    .text_color(ok_fg)
                    .child(cat.tf("updater.installed", &[("version", &version)])),
            );
        }
        UpdateUiState::Error(msg) => {
            col = col
                .child(
                    div()
                        .text_color(err_fg)
                        .child(cat.tf("updater.failed", &[("error", &msg)])),
                )
                .child(secondary_btn(
                    "upd-retry",
                    t("common.retry"),
                    p,
                    cx,
                    Box::new(|a, _, cx| a.check_for_updates_async(true, cx)),
                ));
        }
    }

    col
}
