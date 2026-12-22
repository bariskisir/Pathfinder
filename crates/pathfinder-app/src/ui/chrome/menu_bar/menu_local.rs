use super::menu_local_lfs::lfs_submenu;
use super::menu_local_sub::{open_rename_file, open_reset_modal, resolve_submenu};
use super::{MenuEntry, item, item_if};
use crate::state::{ActiveModal, PathFinderApp};

pub(super) fn build_local_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let has_file = app
        .active_tab()
        .is_some_and(|tab| !tab.selected_files.is_empty());
    let target_stash = app.active_tab().and_then(|tab| {
        tab.previewing_stash
            .as_deref()
            .and_then(|sel| tab.stashes.iter().find(|s| s.selector == sel))
            .or_else(|| tab.stashes.first())
            .map(|s| (s.selector.clone(), s.message.clone()))
    });
    let has_stash = target_stash.is_some();
    let stash_for_apply = target_stash.as_ref().map(|(s, _)| s.clone());
    let stash_for_rename = target_stash.clone();
    let stash_for_drop = target_stash;

    vec![
        item_if(
            "fix-eol",
            t("menu.local.fix_eol"),
            "",
            has_file,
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
        item_if(
            "index-editor",
            t("menu.local.index_editor"),
            format!("{mod_key}+Alt+T"),
            has_file,
            Box::new(PathFinderApp::open_index_editor),
        ),
        MenuEntry::Separator,
        item_if(
            "ignore",
            t("menu.local.ignore"),
            format!("{mod_key}+I"),
            has_file,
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
        item_if(
            "rename-file",
            t("menu.local.rename_file"),
            "F2",
            has_file,
            Box::new(open_rename_file),
        ),
        resolve_submenu(app, mod_key),
        MenuEntry::Separator,
        item_if(
            "toggle-assume",
            t("menu.local.toggle_assume_unchanged"),
            "",
            has_file,
            Box::new(|a, _, cx| a.toggle_assume_unchanged_selected(cx)),
        ),
        item_if(
            "toggle-skip",
            t("menu.local.toggle_skip_worktree"),
            "",
            has_file,
            Box::new(|a, _, cx| a.toggle_skip_worktree_selected(cx)),
        ),
        item_if(
            "fix-case",
            t("menu.local.fix_case"),
            "",
            has_file,
            Box::new(PathFinderApp::open_fix_case_change_modal),
        ),
        item_if(
            "exec-on",
            t("menu.local.set_exec_bit"),
            "",
            has_file,
            Box::new(|a, _, cx| a.set_executable_flag_selected(true, cx)),
        ),
        item_if(
            "exec-off",
            t("menu.local.unset_exec_bit"),
            "",
            has_file,
            Box::new(|a, _, cx| a.set_executable_flag_selected(false, cx)),
        ),
        MenuEntry::Separator,
        item(
            "commit-dlg",
            t("menu.local.commit"),
            format!("{mod_key}+K"),
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ),
        MenuEntry::Separator,
        item(
            "reset-head",
            t("menu.local.reset"),
            format!("{mod_key}+R"),
            Box::new(|a, _, cx| {
                let (hash, short) = a
                    .active_tab()
                    .and_then(|tab| tab.status.branch.oid.clone())
                    .map(|oid| {
                        let s = pathfinder_core::truncate_chars(&oid, 8).to_string();
                        (oid, s)
                    })
                    .unwrap_or_else(|| ("HEAD".to_string(), "HEAD".to_string()));
                a.confirm_reset_commit(hash, short, cx);
            }),
        ),
        item(
            "reset-adv",
            t("menu.local.reset_advanced"),
            format!("{mod_key}+Shift+R"),
            Box::new(|a, w, cx| open_reset_modal(a, true, w, cx)),
        ),
        item(
            "undo-commit",
            t("menu.local.undo_commit"),
            format!("{mod_key}+Alt+R"),
            Box::new(|a, _, cx| a.request_undo_last_commit(cx)),
        ),
        MenuEntry::Separator,
        lfs_submenu(app),
        MenuEntry::Separator,
        item(
            "discard",
            t("menu.local.discard"),
            format!("{mod_key}+Z"),
            Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
        ),
        item_if(
            "rm-cached",
            t("menu.local.rm_cached"),
            format!("{mod_key}+-"),
            has_file,
            Box::new(|a, _, cx| a.remove_selected_from_index(cx)),
        ),
        item_if(
            "delete-file",
            t("menu.local.delete_file"),
            "Delete",
            has_file,
            Box::new(|a, _, cx| a.confirm_delete_selected(cx)),
        ),
        item(
            "clean",
            t("menu.local.clean"),
            "",
            Box::new(|a, _, cx| a.open_clean_dialog(true, false, cx)),
        ),
        MenuEntry::Separator,
        item(
            "stash-all",
            t("menu.local.stash_all"),
            format!("{mod_key}+S"),
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::SaveStash {
                        include_untracked: true,
                        keep_index: false,
                        selected_only: false,
                    },
                    ("Message", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item_if(
            "stash-selection",
            t("menu.local.stash_selection"),
            "",
            has_file,
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::SaveStash {
                        include_untracked: true,
                        keep_index: false,
                        selected_only: true,
                    },
                    ("Message", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item_if(
            "apply-stash",
            t("menu.local.apply_stash"),
            format!("{mod_key}+Shift+S"),
            has_stash,
            Box::new(move |a, _, cx| {
                if let Some(sel) = stash_for_apply.as_deref() {
                    a.apply_stash(sel, cx);
                } else {
                    a.apply_latest_stash(cx);
                }
            }),
        ),
        item_if(
            "rename-stash",
            t("menu.local.rename_stash"),
            "F2",
            has_stash,
            Box::new(move |a, w, cx| {
                if let Some((selector, msg)) = &stash_for_rename {
                    a.open_modal_with_defaults(
                        ActiveModal::RenameStash {
                            selector: selector.clone(),
                        },
                        ("New stash message", msg),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }
            }),
        ),
        item_if(
            "drop-stash",
            t("menu.local.drop_stash"),
            "",
            has_stash,
            Box::new(move |a, _, cx| {
                if let Some((selector, message)) = &stash_for_drop {
                    a.modal = ActiveModal::DropStashConfirm {
                        selector: selector.clone(),
                        message: message.clone(),
                    };
                    cx.notify();
                }
            }),
        ),
        MenuEntry::Separator,
        item(
            "local-gc",
            t("menu.local.run_gc"),
            "",
            Box::new(|a, _, cx| {
                let busy = a.t("busy.gc").to_string();
                let ok = a.t("toast.gc_done").to_string();
                a.run_async_git_op(busy, ok, |repo| repo.gc().map(|_| ()), cx);
            }),
        ),
    ]
}
