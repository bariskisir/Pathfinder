use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use pathfinder_git::ResetMode;

pub(super) fn open_rename_file(
    a: &mut PathFinderApp,
    w: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<PathFinderApp>,
) {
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
}

pub(super) fn open_reset_modal(
    a: &mut PathFinderApp,
    use_selected_commit: bool,
    w: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<PathFinderApp>,
) {
    let target = if use_selected_commit {
        a.active_tab()
            .and_then(|t| t.selected_commit_hash.clone())
            .unwrap_or_else(|| "HEAD".into())
    } else {
        "HEAD".into()
    };
    a.open_modal_with_defaults(
        ActiveModal::ResetToRef {
            target: target.clone(),
            mode: ResetMode::Mixed,
        },
        ("Ref", &target),
        ("", ""),
        ("", ""),
        w,
        cx,
    );
}

pub(super) fn resolve_submenu(app: &PathFinderApp, mod_key: &str) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-resolve",
        t("menu.local.resolve"),
        vec![
            item(
                "conflict-solver",
                t("menu.local.conflict_solver"),
                format!("{mod_key}+Alt+C"),
                Box::new(|a, _, cx| a.open_conflict_solver(None, cx)),
            ),
            item(
                "mark-resolved",
                t("menu.local.mark_resolved"),
                "",
                Box::new(|a, _, cx| a.mark_conflict_resolved_selected(cx)),
            ),
            MenuEntry::Separator,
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
                "recreate-conflict",
                t("menu.local.recreate_conflict"),
                "",
                Box::new(|a, _, cx| a.recreate_conflict_selected(cx)),
            ),
            MenuEntry::Separator,
            item(
                "rerere",
                t("menu.local.rerere"),
                "",
                Box::new(crate::state::PathFinderApp::open_rerere_manager),
            ),
        ],
    )
}

pub(super) fn stash_submenu(app: &PathFinderApp, mod_key: &str) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-stash",
        t("menu.local.stash_menu"),
        vec![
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
        ],
    )
}
