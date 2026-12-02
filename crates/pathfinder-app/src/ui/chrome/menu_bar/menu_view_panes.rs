use super::{MenuEntry, check, item};
use crate::state::PathFinderApp;

pub(super) fn pane_visibility_entries(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let pv = &app.settings.pane_visibility;

    vec![
        item(
            "pane-repos",
            check(pv.repositories, t("menu.view.pane_repos")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.repositories = !a.settings.pane_visibility.repositories;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-branches",
            check(pv.branches, t("menu.view.pane_branches")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.branches = !a.settings.pane_visibility.branches;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-files",
            check(pv.files, t("menu.view.pane_files")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.files = !a.settings.pane_visibility.files;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-changes",
            check(pv.changes, t("menu.view.pane_changes")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.changes = !a.settings.pane_visibility.changes;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-commit",
            check(pv.commit, t("menu.view.pane_commit")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.commit = !a.settings.pane_visibility.commit;
                a.persist_settings();
                cx.notify();
            }),
        ),
        item(
            "pane-journal",
            check(pv.journal, t("menu.view.pane_journal")),
            "",
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.journal = !a.settings.pane_visibility.journal;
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
