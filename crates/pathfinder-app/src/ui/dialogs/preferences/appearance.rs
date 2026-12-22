use super::appearance_scale::render_ui_scale_control;
use super::appearance_theme::{
    render_font_family_selector, render_language_grid, render_theme_cards,
};
use super::controls::{pref_chk_row, pref_pill, pref_radio_row, pref_section_heading};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_pattern_example;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{FilenameMatchMode, PathFinderPalette};

/// `User Interface` page matching Screenshot 150:
/// Language*, Theme*, UI Scale (no 75/100/300 tick labels), Show Welcome Dialog,
/// Double-Clicking Local File radio, File Name Matches* radio, Date/Time Format* with live
/// Example previews, Show verbose dates, Typography, and Scrollbar visibility.
pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let box_bg = color_to_hsla(p.sidebar_bg);

    let ui_fs = app.settings.ui_font_size;
    let mono_fs = app.settings.mono_font_size;
    let sb_always = app.settings.scrollbar_always_visible;
    let match_mode = app.settings.filename_match_mode;
    let date_fmt = app.settings.date_format.clone();
    let time_fmt = app.settings.time_format.clone();
    let date_example = format_pattern_example(&date_fmt);
    let time_example = format_pattern_example(&time_fmt);

    let mut date_row = div().flex().items_center().flex_wrap().gap(px(5.0));
    for pat in ["yyyy-MM-dd", "dd.MM.yyyy", "MM/dd/yyyy", "dd MMM yyyy"] {
        date_row = date_row.child(pref_pill(
            format!("pr-dfmt-{pat}"),
            pat,
            date_fmt == pat,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.date_format = pat.to_string();
                a.persist_settings();
                cx.notify();
            }),
        ));
    }

    let mut time_row = div().flex().items_center().flex_wrap().gap(px(5.0));
    for pat in ["HH:mm", "HH:mm:ss", "hh:mm a"] {
        time_row = time_row.child(pref_pill(
            format!("pr-tfmt-{pat}"),
            pat,
            time_fmt == pat,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.time_format = pat.to_string();
                a.persist_settings();
                cx.notify();
            }),
        ));
    }

    div()
        .id("prefs-appearance-body")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.theme_heading"), p))
        .child(render_theme_cards(app, p, cx))
        .child(render_ui_scale_control(app, p, cx))
        .child(pref_section_heading(t("prefs.language_heading"), p))
        .child(render_language_grid(app, p, cx))
        .child(pref_chk_row(
            "pr-welcome-dlg",
            t("prefs.show_welcome_dialog"),
            app.settings.show_welcome_dialog,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_welcome_dialog = !a.settings.show_welcome_dialog;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_section_heading(t("prefs.dblclick_file_heading"), p))
        .child(pref_radio_row(
            "pr-dblclick-compare",
            t("prefs.dblclick_compare"),
            !app.settings.double_click_stages,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.double_click_stages = false;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_radio_row(
            "pr-dblclick-stages",
            t("prefs.double_click_stages"),
            app.settings.double_click_stages,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.double_click_stages = true;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_section_heading(t("prefs.filename_match_heading"), p))
        .child(pref_radio_row(
            "pr-fn-exact",
            t("prefs.filename_match_exact"),
            match_mode == FilenameMatchMode::Exact,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.filename_match_mode = FilenameMatchMode::Exact;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_radio_row(
            "pr-fn-icase",
            t("prefs.filename_match_icase"),
            match_mode == FilenameMatchMode::IgnoreCase,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.filename_match_mode = FilenameMatchMode::IgnoreCase;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_radio_row(
            "pr-fn-smart",
            t("prefs.filename_match_smart"),
            match_mode == FilenameMatchMode::SmartUpperCase,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.filename_match_mode = FilenameMatchMode::SmartUpperCase;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_section_heading(t("prefs.date_format"), p))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(date_row)
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(3.0))
                        .bg(box_bg)
                        .border_1()
                        .border_color(border)
                        .text_color(muted)
                        .child(format!("{}: {date_example}", t("prefs.example"))),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(time_row)
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(3.0))
                        .bg(box_bg)
                        .border_1()
                        .border_color(border)
                        .text_color(muted)
                        .child(format!("{}: {time_example}", t("prefs.example"))),
                ),
        )
        .child(pref_chk_row(
            "pr-verbose-dates",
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
        .child(pref_section_heading(t("prefs.typography_heading"), p))
        .child(render_font_family_selector(app, p, cx))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_color(muted).child(t("prefs.ui_font_size")))
                        .child(pref_pill(
                            "pr-uifs-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.ui_font_size =
                                    (a.settings.ui_font_size - 0.5).clamp(11.0, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        ))
                        .child(format!("{ui_fs:.1}px"))
                        .child(pref_pill(
                            "pr-uifs-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.ui_font_size =
                                    (a.settings.ui_font_size + 0.5).clamp(11.0, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_color(muted).child(t("prefs.mono_font_size")))
                        .child(pref_pill(
                            "pr-mfs-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size - 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        ))
                        .child(format!("{mono_fs:.1}px"))
                        .child(pref_pill(
                            "pr-mfs-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size + 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        )),
                ),
        )
        .child(pref_chk_row(
            "pr-sb-always",
            t("prefs.scrollbar_always"),
            sb_always,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.scrollbar_always_visible = !a.settings.scrollbar_always_visible;
                a.apply_appearance_prefs(cx);
            }),
        ))
        .into_any_element()
}
