use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{AppContext, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_standard_window(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_standard_window"), p))
        .child(pref_chk_row(
            "pr-sw-reopen",
            t("prefs.reopen_last_repos"),
            app.settings.reopen_last_repos,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.reopen_last_repos = !a.settings.reopen_last_repos;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-sw-autoref",
            t("prefs.auto_refresh"),
            app.settings.auto_refresh_enabled,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.auto_refresh_enabled = !a.settings.auto_refresh_enabled;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().text_color(muted).child(t("prefs.mode_standard_desc")))
        .into_any_element()
}

pub(super) fn render_log_wt(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_log_wt"), p))
        .child(pref_chk_row(
            "pr-lwt-sep",
            t("menu.view.separate_wt_index"),
            app.settings.file_filters.separate_working_tree_and_index,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.separate_working_tree_and_index =
                    !a.settings.file_filters.separate_working_tree_and_index;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-lwt-rec",
            t("menu.view.files_from_subdirs"),
            app.settings.file_filters.recursive_subdirectories,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.file_filters.recursive_subdirectories =
                    !a.settings.file_filters.recursive_subdirectories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-lwt-ren",
            t("prefs.detect_renames"),
            app.settings.detect_renames,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.detect_renames = !a.settings.detect_renames;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .into_any_element()
}

pub(super) fn render_log_options(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_log"), p))
        .child(pref_chk_row(
            "pr-log-regex",
            t("files.regex_filter"),
            app.settings.log_filter_regex,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.log_filter_regex = !a.settings.log_filter_regex;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-log-verbose",
            t("prefs.verbose_dates"),
            app.settings.verbose_dates,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.verbose_dates = !a.settings.verbose_dates;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .into_any_element()
}

pub(super) fn render_background_commands(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let cur_secs = app.settings.auto_fetch_interval_secs;

    let mut interval_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().text_color(muted).child("Auto-fetch interval:"));
    for secs in [0u64, 60, 300, 600] {
        let lbl = if secs == 0 {
            "Off".to_string()
        } else {
            format!("{}m", secs / 60)
        };
        interval_row = interval_row.child(pref_pill(
            format!("pr-bg-int-{secs}"),
            lbl,
            cur_secs == secs,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.auto_fetch_interval_secs = secs;
                a.persist_settings();
                cx.notify();
            }),
        ));
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_bg_commands"), p))
        .child(pref_chk_row(
            "pr-bg-ref",
            t("prefs.refresh_in_background"),
            app.settings.refresh_in_background,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.refresh_in_background = !a.settings.refresh_in_background;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-bg-autoref",
            t("prefs.auto_refresh"),
            app.settings.auto_refresh_enabled,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.auto_refresh_enabled = !a.settings.auto_refresh_enabled;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(interval_row)
        .into_any_element()
}

/// `Git Executable` page matching Screenshot 138:
/// Path input + Browse + Recheck + green `✓ Git Version` status indicator + global identity quick-save.
pub(super) fn render_git_executable(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);
    let avail = app.git_installation.is_available();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.git_path_heading"), p))
        .child(modal_field(
            t("prefs.git_path_override"),
            &app.pref_git_path_input,
            muted,
        ))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(secondary_btn(
                    "pr-git-browse",
                    t("common.browse"),
                    p,
                    cx,
                    Box::new(|_, w, cx| {
                        let wh = w.window_handle();
                        cx.spawn(
                            async move |this: gpui_kit::WeakEntity<PathFinderApp>,
                                        cx: &mut gpui_kit::AsyncApp| {
                                let file = cx
                                    .background_executor()
                                    .spawn(async move {
                                        rfd::FileDialog::new()
                                            .set_title("Select Git Executable")
                                            .pick_file()
                                    })
                                    .await;
                                if let Some(f) = file {
                                    let s = f.to_string_lossy().into_owned();
                                    let _ = cx.update_window(wh, |_, window, cx| {
                                        let _ = this.update(cx, |app, cx| {
                                            app.pref_git_path_input
                                                .update(cx, |inp, cx| inp.set_value(s, window, cx));
                                        });
                                    });
                                }
                            },
                        )
                        .detach();
                    }),
                ))
                .child(primary_btn(
                    "pr-git-apply",
                    t("common.recheck"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        let raw = a.pref_git_path_input.read(cx).value().to_string();
                        let custom = (!raw.trim().is_empty()).then(|| PathBuf::from(raw));
                        a.recheck_system_git(custom, cx);
                    }),
                )),
        )
        .child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .border_1()
                .border_color(color_to_hsla(p.border))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(if avail { ok_fg } else { err_fg })
                                .child(if avail { "✓" } else { "✕" }),
                        )
                        .child(div().text_color(muted).child(t("prefs.git_version_label")))
                        .child(div().font_family("Consolas").child(app.git_version.clone())),
                )
                .child(
                    div()
                        .font_family("Consolas")
                        .text_color(muted)
                        .child(app.runner.git_executable().display().to_string()),
                ),
        )
        .child(pref_section_heading(t("prefs.git_identity_heading"), p))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(div().flex_1().child(modal_field(
                    t("prefs.git_user_name"),
                    &app.pref_git_name_input,
                    muted,
                )))
                .child(div().flex_1().child(modal_field(
                    t("prefs.git_user_email"),
                    &app.pref_git_email_input,
                    muted,
                ))),
        )
        .child(div().flex().justify_end().child(primary_btn(
            "pr-git-id-save",
            t("prefs.save_identity"),
            p,
            cx,
            Box::new(|a, _, cx| a.save_global_git_identity(cx)),
        )))
        .into_any_element()
}

/// `Authentication` page matching Screenshot 148 (System SSH & Git Credential Helper —
/// NO third-party Hosting Providers or OAuth integrations).
pub(super) fn render_authentication(
    app: &PathFinderApp,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_authentication"), p))
        .child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .border_1()
                .border_color(color_to_hsla(p.border))
                .text_color(muted)
                .child(t("prefs.auth_ssh_hint")),
        )
        .into_any_element()
}
