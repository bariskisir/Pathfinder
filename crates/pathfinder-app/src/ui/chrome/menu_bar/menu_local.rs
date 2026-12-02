use super::menu_local_files::local_file_entries;
use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};

pub(super) fn build_local_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        item(
            "commit-dlg",
            t("menu.local.commit"),
            format!("{mod_key}+K"),
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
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
            "file-compare",
            t("ctx.file.compare"),
            "F4",
            Box::new(|a, _, cx| a.open_file_compare(None, cx)),
        ),
        item(
            "index-editor",
            t("menu.local.index_editor"),
            format!("{mod_key}+Shift+I"),
            Box::new(|a, w, cx| a.open_index_editor(w, cx)),
        ),
        MenuEntry::Separator,
        item(
            "amend",
            t("menu.local.amend"),
            "",
            Box::new(|a, w, cx| a.toggle_commit_amend(w, cx)),
        ),
        item(
            "undo-commit",
            t("menu.local.undo_commit"),
            "",
            Box::new(|a, _, cx| a.undo_last_commit(cx)),
        ),
        MenuEntry::Separator,
        item(
            "save-stash",
            t("menu.local.save_stash"),
            format!("{mod_key}+Shift+S"),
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
        item(
            "apply-stash",
            t("menu.local.apply_stash"),
            "",
            Box::new(|a, _, cx| a.apply_latest_stash(cx)),
        ),
        item(
            "pop-stash",
            t("menu.local.pop_stash"),
            "",
            Box::new(|a, _, cx| a.pop_latest_stash(cx)),
        ),
        MenuEntry::Separator,
        item(
            "conflict-solver",
            t("menu.local.conflict_solver"),
            format!("{mod_key}+Alt+C"),
            Box::new(|a, _, cx| a.open_conflict_solver(None, cx)),
        ),
        item(
            "resolve-ours",
            t("menu.local.resolve_ours"),
            "",
            Box::new(|a, _, cx| a.resolve_selected_conflict_side(false, cx)),
        ),
        item(
            "resolve-theirs",
            t("menu.local.resolve_theirs"),
            "",
            Box::new(|a, _, cx| a.resolve_selected_conflict_side(true, cx)),
        ),
        item(
            "rerere",
            t("menu.local.rerere"),
            "",
            Box::new(|a, w, cx| a.open_rerere_manager(w, cx)),
        ),
        MenuEntry::Separator,
    ];

    out.extend(local_file_entries(app, mod_key));
    out
}
