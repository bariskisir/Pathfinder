use super::menu_view_panes::pane_visibility_entries;
use super::{MenuEntry, check, item};
use crate::state::PathFinderApp;
use pathfinder_core::{DiffViewMode, Perspective, ThemePreference};

pub(super) fn build_view_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let ff = &app.settings.file_filters;

    let mut out = vec![
        item(
            "persp-wt",
            check(
                app.perspective == Perspective::WorkingTree,
                t("menu.view.working_tree"),
            ),
            "Alt+1",
            Box::new(|a, _, cx| a.set_perspective(Perspective::WorkingTree, cx)),
        ),
        item(
            "persp-wf",
            check(
                app.perspective == Perspective::Workflow,
                t("menu.view.workflow"),
            ),
            "Alt+2",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Workflow, cx)),
        ),
        item(
            "persp-log",
            check(
                app.perspective == Perspective::LogGraph,
                t("menu.view.log_graph"),
            ),
            "Alt+3",
            Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
        ),
        MenuEntry::Separator,
    ];

    out.extend(pane_visibility_entries(app, mod_key));

    out.extend([
        MenuEntry::Separator,
        item(
            "flt-unchanged",
            check(ff.show_unchanged, t("menu.view.show_unchanged")),
            "",
            Box::new(|a, _, cx| {
                a.settings.file_filters.show_unchanged = !a.settings.file_filters.show_unchanged;
                a.persist_settings();
                a.refresh_active_repo(cx);
            }),
        ),
        item(
            "flt-ignored",
            check(ff.show_ignored, t("menu.view.show_ignored")),
            "",
            Box::new(|a, _, cx| {
                a.settings.file_filters.show_ignored = !a.settings.file_filters.show_ignored;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ),
        item(
            "diff-split",
            check(
                app.settings.diff_mode == DiffViewMode::Split,
                t("menu.view.split_diff"),
            ),
            "",
            Box::new(|a, _, cx| {
                let next = if a.settings.diff_mode == DiffViewMode::Split {
                    DiffViewMode::Unified
                } else {
                    DiffViewMode::Split
                };
                a.toggle_diff_view_mode(next, cx);
            }),
        ),
        item(
            "diff-compact",
            check(app.settings.diff_compact, t("prefs.diff_compact")),
            "",
            Box::new(|a, _, cx| a.toggle_diff_compact(cx)),
        ),
        item(
            "diff-wrap",
            check(app.settings.diff_word_wrap, t("prefs.diff_word_wrap")),
            "",
            Box::new(|a, _, cx| a.toggle_diff_word_wrap(cx)),
        ),
        MenuEntry::Separator,
        item(
            "theme-sys",
            check(
                app.settings.theme == ThemePreference::System,
                t("menu.view.theme_system"),
            ),
            "",
            Box::new(|a, w, cx| a.set_theme_preference(ThemePreference::System, Some(w), cx)),
        ),
        item(
            "theme-dark",
            check(
                app.settings.theme == ThemePreference::Dark,
                t("menu.view.theme_dark"),
            ),
            "",
            Box::new(|a, w, cx| a.set_theme_preference(ThemePreference::Dark, Some(w), cx)),
        ),
        item(
            "theme-light",
            check(
                app.settings.theme == ThemePreference::Light,
                t("menu.view.theme_light"),
            ),
            "",
            Box::new(|a, w, cx| a.set_theme_preference(ThemePreference::Light, Some(w), cx)),
        ),
        MenuEntry::Separator,
        item(
            "reset-layout",
            t("menu.view.reset_layout"),
            "",
            Box::new(|a, _, cx| {
                a.settings.reset_layout();
                a.persist_settings();
                cx.notify();
            }),
        ),
    ]);

    out
}
