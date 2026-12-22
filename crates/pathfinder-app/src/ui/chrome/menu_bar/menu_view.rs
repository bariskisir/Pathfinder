use super::menu_view_panes::theme_submenu;
use super::{MenuEntry, check, item, submenu};
use crate::state::PathFinderApp;
use pathfinder_core::{ChangesScope, DiffViewMode, FileFilterSettings, WorkingTreeJournalPosition};

fn flt_item(
    id: &'static str,
    on: bool,
    label: String,
    shortcut: String,
    refresh_full: bool,
    refresh_fast: bool,
    toggle: fn(&mut FileFilterSettings),
) -> MenuEntry {
    item(
        id,
        check(on, label),
        shortcut,
        Box::new(move |a, _, cx| {
            toggle(&mut a.settings.file_filters);
            a.persist_settings();
            if refresh_full {
                a.refresh_active_repo(cx);
            } else if refresh_fast {
                a.refresh_active_repo_with_recount(false, cx);
            } else {
                cx.notify();
            }
        }),
    )
}

pub(super) fn build_view_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let ff = &app.settings.file_filters;

    vec![
        item(
            "prev-change",
            t("menu.view.prev_change"),
            "Shift+F6",
            Box::new(|a, _, cx| a.navigate_diff_change(-1, cx)),
        ),
        item(
            "next-change",
            t("menu.view.next_change"),
            "F6",
            Box::new(|a, _, cx| a.navigate_diff_change(1, cx)),
        ),
        MenuEntry::Separator,
        item(
            "refresh",
            t("menu.repo.refresh"),
            "F5",
            Box::new(|a, _, cx| a.refresh_active_repo(cx)),
        ),
        item(
            "show-toolbar",
            check(app.settings.show_toolbar, t("menu.view.show_toolbar")),
            "",
            Box::new(|a, _, cx| a.toggle_show_toolbar(cx)),
        ),
        MenuEntry::Separator,
        flt_item(
            "sep-wt-idx",
            ff.separate_working_tree_and_index,
            t("menu.view.separate_wt_index"),
            String::new(),
            false,
            false,
            |f| f.separate_working_tree_and_index = !f.separate_working_tree_and_index,
        ),
        flt_item(
            "flt-subdirs",
            ff.recursive_subdirectories,
            t("menu.view.files_from_subdirs"),
            format!("{mod_key}+0"),
            false,
            false,
            |f| f.recursive_subdirectories = !f.recursive_subdirectories,
        ),
        MenuEntry::Separator,
        flt_item(
            "flt-unchanged",
            ff.show_unchanged,
            t("menu.view.show_unchanged"),
            format!("{mod_key}+1"),
            true,
            false,
            |f| f.show_unchanged = !f.show_unchanged,
        ),
        flt_item(
            "flt-untracked",
            ff.show_untracked,
            t("menu.view.show_untracked"),
            format!("{mod_key}+2"),
            false,
            false,
            |f| f.show_untracked = !f.show_untracked,
        ),
        flt_item(
            "flt-ignored",
            ff.show_ignored,
            t("menu.view.show_ignored"),
            format!("{mod_key}+3"),
            false,
            true,
            |f| f.show_ignored = !f.show_ignored,
        ),
        flt_item(
            "flt-assume",
            ff.show_assume_unchanged,
            t("menu.view.show_assume_unchanged"),
            format!("{mod_key}+4"),
            false,
            true,
            |f| f.show_assume_unchanged = !f.show_assume_unchanged,
        ),
        flt_item(
            "flt-skipped",
            ff.show_skipped,
            t("menu.view.show_skipped"),
            format!("{mod_key}+5"),
            false,
            true,
            |f| f.show_skipped = !f.show_skipped,
        ),
        flt_item(
            "flt-renames",
            ff.show_rename_sources,
            t("menu.view.show_rename_sources"),
            format!("{mod_key}+6"),
            false,
            false,
            |f| f.show_rename_sources = !f.show_rename_sources,
        ),
        flt_item(
            "flt-submodules",
            ff.show_submodules,
            t("menu.view.show_submodules"),
            format!("{mod_key}+7"),
            false,
            false,
            |f| f.show_submodules = !f.show_submodules,
        ),
        MenuEntry::Separator,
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
        item(
            "diff-eol",
            check(
                app.settings.diff_show_line_endings,
                t("menu.view.show_line_endings"),
            ),
            "",
            Box::new(|a, _, cx| {
                a.settings.diff_show_line_endings = !a.settings.diff_show_line_endings;
                a.persist_settings();
                cx.notify();
            }),
        ),
        MenuEntry::Separator,
        item(
            "group-dirs",
            check(
                app.settings.changes_group_directories,
                t("files.group_by_directory"),
            ),
            "",
            Box::new(|a, _, cx| {
                a.settings.changes_group_directories = !a.settings.changes_group_directories;
                a.persist_settings();
                cx.notify();
            }),
        ),
        submenu(
            "changes-scope",
            t("files.scope_label"),
            vec![
                item(
                    "scope-all",
                    check(
                        app.settings.changes_scope == ChangesScope::AllChanges,
                        t("files.scope_all"),
                    ),
                    "",
                    Box::new(|a, _, cx| {
                        a.settings.changes_scope = ChangesScope::AllChanges;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
                item(
                    "scope-wt",
                    check(
                        app.settings.changes_scope == ChangesScope::WorkingTreeOnly,
                        t("files.scope_working_tree"),
                    ),
                    "",
                    Box::new(|a, _, cx| {
                        a.settings.changes_scope = ChangesScope::WorkingTreeOnly;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
                item(
                    "scope-idx",
                    check(
                        app.settings.changes_scope == ChangesScope::StagedOnly,
                        t("files.scope_staged"),
                    ),
                    "",
                    Box::new(|a, _, cx| {
                        a.settings.changes_scope = ChangesScope::StagedOnly;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
            ],
        ),
        submenu(
            "journal-pos",
            t("prefs.journal_position"),
            vec![
                item(
                    "jpos-right",
                    check(
                        app.settings.working_tree_journal_position
                            == WorkingTreeJournalPosition::Right,
                        t("prefs.journal_position_right"),
                    ),
                    "",
                    Box::new(|a, _, cx| {
                        a.settings.working_tree_journal_position =
                            WorkingTreeJournalPosition::Right;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
                item(
                    "jpos-bottom",
                    check(
                        app.settings.working_tree_journal_position
                            == WorkingTreeJournalPosition::Bottom,
                        t("prefs.journal_position_bottom"),
                    ),
                    "",
                    Box::new(|a, _, cx| {
                        a.settings.working_tree_journal_position =
                            WorkingTreeJournalPosition::Bottom;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
            ],
        ),
        theme_submenu(app),
    ]
}
