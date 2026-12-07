use super::menu_local_lfs::{lfs_submenu, patch_archive_submenu};
use super::menu_local_sub::{open_rename_file, open_reset_modal, resolve_submenu, stash_submenu};
use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};

pub(super) fn build_local_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();

    vec![
        item(
            "fix-eol",
            t("menu.local.fix_eol"),
            "",
            Box::new(|a, _, cx| a.fix_line_endings_selected(cx)),
        ),
        MenuEntry::Separator,
        item(
            "stage",
            t("menu.local.stage"),
            format!("{mod_key}+T"),
            Box::new(|a, _, cx| a.stage_selected_files(cx)),
        ),
        item(
            "unstage",
            t("menu.local.unstage"),
            format!("{mod_key}+Shift+T"),
            Box::new(|a, _, cx| a.unstage_selected_files(cx)),
        ),
        item(
            "stage-all",
            t("menu.local.stage_all"),
            format!("{mod_key}+Shift+A"),
            Box::new(|a, _, cx| a.stage_all(cx)),
        ),
        item(
            "unstage-all",
            t("menu.local.unstage_all"),
            format!("{mod_key}+Alt+A"),
            Box::new(|a, _, cx| a.unstage_all(cx)),
        ),
        item(
            "index-editor",
            t("menu.local.index_editor"),
            format!("{mod_key}+Shift+I"),
            Box::new(crate::state::PathFinderApp::open_index_editor),
        ),
        MenuEntry::Separator,
        item(
            "ignore",
            t("menu.local.ignore"),
            format!("{mod_key}+I"),
            Box::new(|a, w, cx| {
                let def = a
                    .active_tab()
                    .and_then(|tab| tab.selected_files.first().cloned())
                    .unwrap_or_default();
                a.open_modal_with_defaults(
                    ActiveModal::AddIgnoreRule {
                        local_exclude: false,
                    },
                    ("Pattern", &def),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "edit-ignore",
            t("menu.local.edit_ignore"),
            "",
            Box::new(|a, w, cx| a.open_edit_ignore_file_modal(false, w, cx)),
        ),
        item(
            "rename-file",
            t("menu.local.rename_file"),
            "F2",
            Box::new(open_rename_file),
        ),
        resolve_submenu(app, mod_key),
        MenuEntry::Separator,
        item(
            "toggle-assume",
            t("menu.local.toggle_assume_unchanged"),
            "",
            Box::new(|a, _, cx| a.toggle_assume_unchanged_selected(cx)),
        ),
        item(
            "toggle-skip",
            t("menu.local.toggle_skip_worktree"),
            "",
            Box::new(|a, _, cx| a.toggle_skip_worktree_selected(cx)),
        ),
        item(
            "fix-case",
            t("menu.local.fix_case"),
            "",
            Box::new(crate::state::PathFinderApp::open_fix_case_change_modal),
        ),
        MenuEntry::Separator,
        item(
            "commit-dlg",
            t("menu.local.commit"),
            format!("{mod_key}+K"),
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ),
        item(
            "amend",
            t("menu.local.amend"),
            "",
            Box::new(crate::state::PathFinderApp::toggle_commit_amend),
        ),
        item(
            "reset-head",
            t("menu.local.reset"),
            "",
            Box::new(|a, w, cx| open_reset_modal(a, false, w, cx)),
        ),
        item(
            "reset-adv",
            t("menu.local.reset_advanced"),
            "",
            Box::new(|a, w, cx| open_reset_modal(a, true, w, cx)),
        ),
        item(
            "undo-commit",
            t("menu.local.undo_commit"),
            "",
            Box::new(|a, _, cx| a.request_undo_last_commit(cx)),
        ),
        MenuEntry::Separator,
        stash_submenu(app, mod_key),
        lfs_submenu(app),
        MenuEntry::Separator,
        item(
            "discard",
            t("menu.local.discard"),
            format!("{mod_key}+Shift+Z"),
            Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
        ),
        item(
            "rm-cached",
            t("menu.local.rm_cached"),
            "",
            Box::new(|a, _, cx| a.remove_selected_from_index(cx)),
        ),
        item(
            "delete-file",
            t("menu.local.delete_file"),
            "Delete",
            Box::new(|a, _, cx| a.confirm_delete_selected(cx)),
        ),
        item(
            "clean",
            t("menu.local.clean"),
            "",
            Box::new(|a, _, cx| a.open_clean_dialog(true, false, cx)),
        ),
        MenuEntry::Separator,
        patch_archive_submenu(app),
    ]
}
