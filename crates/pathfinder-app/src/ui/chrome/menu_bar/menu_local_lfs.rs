use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn lfs_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-lfs",
        t("menu.local.lfs_menu"),
        vec![
            item(
                "lfs-mgr",
                t("menu.local.lfs"),
                "",
                Box::new(crate::state::PathFinderApp::open_lfs_manager),
            ),
            MenuEntry::Separator,
            item(
                "lfs-install",
                t("menu.local.lfs_install"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("busy.lfs").to_string();
                    let ok = a.t("toast.lfs_installed").to_string();
                    a.run_async_git_op(busy, ok, |repo| repo.lfs_install(), cx);
                }),
            ),
            item(
                "lfs-track",
                t("menu.local.lfs_track"),
                "",
                Box::new(crate::state::PathFinderApp::open_lfs_manager),
            ),
            item(
                "lfs-pull",
                t("menu.local.lfs_pull"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("busy.lfs").to_string();
                    let ok = a.t("toast.lfs_done").to_string();
                    a.run_async_git_op(busy, ok, |repo| repo.lfs_pull(), cx);
                }),
            ),
            item(
                "lfs-prune",
                t("menu.local.lfs_prune"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("busy.lfs").to_string();
                    let ok = a.t("toast.lfs_done").to_string();
                    a.run_async_git_op(busy, ok, |repo| repo.lfs_prune().map(|_| ()), cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "lfs-lock",
                t("menu.local.lfs_lock"),
                "",
                Box::new(|a, _, cx| lfs_lock_toggle(a, true, cx)),
            ),
            item(
                "lfs-unlock",
                t("menu.local.lfs_unlock"),
                "",
                Box::new(|a, _, cx| lfs_lock_toggle(a, false, cx)),
            ),
        ],
    )
}

fn lfs_lock_toggle(a: &mut PathFinderApp, lock: bool, cx: &mut gpui_kit::Context<PathFinderApp>) {
    let Some(sel) = a
        .active_tab()
        .and_then(|t| t.selected_files.first().cloned())
    else {
        let msg = a.t("toast.select_file_first").to_string();
        a.notify_toast(ToastKind::Warning, msg, cx);
        return;
    };
    let busy = a.t("busy.lfs").to_string();
    let ok = a.t("toast.lfs_done").to_string();
    a.run_async_git_op(
        busy,
        ok,
        move |repo| {
            if lock {
                repo.lfs_lock(&sel)
            } else {
                repo.lfs_unlock(&sel, false)
            }
        },
        cx,
    );
}

pub(super) fn patch_archive_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-export",
        t("menu.local.export_menu"),
        vec![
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
        ],
    )
}
