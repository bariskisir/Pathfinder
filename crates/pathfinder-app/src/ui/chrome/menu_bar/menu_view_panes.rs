use super::{MenuEntry, check, item, submenu};
use crate::state::PathFinderApp;
use pathfinder_core::ThemePreference;

pub(super) fn theme_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "theme-sub",
        t("prefs.theme_heading"),
        vec![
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
        ],
    )
}

pub(super) fn pane_visibility_entries(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let pv = &app.settings.pane_visibility;

    vec![
        item(
            "pane-repos",
            check(pv.repositories, t("menu.view.pane_repos")),
            format!("{mod_key}+Shift+1"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.repositories = !a.settings.pane_visibility.repositories;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-branches",
            check(pv.branches, t("menu.view.pane_branches")),
            format!("{mod_key}+Shift+2"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.branches = !a.settings.pane_visibility.branches;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-files",
            check(pv.files, t("menu.view.pane_files")),
            format!("{mod_key}+Shift+3"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.files = !a.settings.pane_visibility.files;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-changes",
            check(pv.changes, t("menu.view.pane_changes")),
            format!("{mod_key}+Shift+4"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.changes = !a.settings.pane_visibility.changes;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-journal",
            check(pv.journal, t("menu.view.pane_journal")),
            format!("{mod_key}+Shift+5"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.journal = !a.settings.pane_visibility.journal;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-commit",
            check(pv.commit, t("menu.view.pane_commit")),
            format!("{mod_key}+Shift+6"),
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.commit = !a.settings.pane_visibility.commit;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-output",
            check(pv.output, t("menu.view.pane_output")),
            format!("{mod_key}+`"),
            Box::new(|a, _, cx| a.toggle_output_pane(cx)),
        ),
    ]
}
