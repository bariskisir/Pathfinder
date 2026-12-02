use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn local_file_entries(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "rename-file",
            t("menu.local.rename_file"),
            "",
            Box::new(|a, w, cx| {
                let Some(sel) = a
                    .active_tab()
                    .and_then(|tab| tab.selected_files.first().cloned())
                else {
                    let msg = a.t("toast.select_file_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                    return;
                };
                a.open_modal_with_defaults(
                    ActiveModal::RenameFile { path: sel.clone() },
                    ("New path", &sel),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "delete-file",
            t("menu.local.delete_file"),
            "",
            Box::new(|a, _, cx| a.confirm_delete_selected(cx)),
        ),
        item(
            "discard",
            t("menu.local.discard"),
            format!("{mod_key}+Shift+Z"),
            Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
        ),
        item(
            "clean",
            t("menu.local.clean"),
            "",
            Box::new(|a, _, cx| a.open_clean_dialog(true, false, cx)),
        ),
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
            "assume-unchanged",
            t("menu.local.assume_unchanged"),
            "",
            Box::new(|a, _, cx| a.set_assume_unchanged_selected(true, cx)),
        ),
        item(
            "clear-assume-unchanged",
            t("menu.local.clear_assume_unchanged"),
            "",
            Box::new(|a, _, cx| a.set_assume_unchanged_selected(false, cx)),
        ),
        item(
            "skip-worktree",
            t("menu.local.skip_worktree"),
            "",
            Box::new(|a, _, cx| a.set_skip_worktree_selected(true, cx)),
        ),
        item(
            "clear-skip-worktree",
            t("menu.local.clear_skip_worktree"),
            "",
            Box::new(|a, _, cx| a.set_skip_worktree_selected(false, cx)),
        ),
        item(
            "rm-cached",
            t("menu.local.rm_cached"),
            "",
            Box::new(|a, _, cx| a.remove_selected_from_index(cx)),
        ),
        MenuEntry::Separator,
        item(
            "patch",
            t("menu.local.patch"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::PatchDialog,
                    ("Path", ""),
                    ("Revspec", "-1"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "archive",
            t("menu.local.archive"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateArchive,
                    ("Ref", "HEAD"),
                    ("Output", "archive.zip"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "bundle",
            t("menu.local.bundle"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::BundleDialog,
                    ("Bundle file path", "repo.bundle"),
                    ("Refs", "--all"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "lfs",
            t("menu.local.lfs"),
            "",
            Box::new(|a, w, cx| a.open_lfs_manager(w, cx)),
        ),
    ]
}
