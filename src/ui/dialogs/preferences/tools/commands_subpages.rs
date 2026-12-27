use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use crate::foundation::PathFinderPalette;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{AppContext, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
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

    let mut interval_row =
        div().flex().items_center().gap(px(6.0)).child(div().text_color(muted).child(t("prefs.auto_interval")));
    for secs in [0u64, 60, 300, 600] {
        let lbl =
            if secs == 0 { t("prefs.off") } else { cat.tf("prefs.minutes", &[("n", &(secs / 60).to_string())]) };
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

#[path = "authentication.rs"]
mod authentication;
pub(super) use authentication::render_authentication;
pub(super) use authentication::render_git_executable;
