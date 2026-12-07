use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn open_pull_options_modal(
    a: &mut PathFinderApp,
    w: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<PathFinderApp>,
) {
    let (rem, br) = a
        .active_tab()
        .map(|tab| {
            if tab.status.branch.upstream.is_some() {
                (String::new(), String::new())
            } else {
                let r = tab
                    .remotes
                    .iter()
                    .find(|r| r.name == "origin")
                    .or_else(|| tab.remotes.first())
                    .map(|r| r.name.clone())
                    .unwrap_or_default();
                let b = tab.status.branch.head_name.clone().unwrap_or_default();
                (r, b)
            }
        })
        .unwrap_or_default();
    let mode = a.default_pull_mode();
    let (autostash, prune) = (a.settings.pull_autostash, a.settings.fetch_prune);
    a.open_modal_with_defaults(
        ActiveModal::PullOptions {
            mode,
            autostash,
            prune,
        },
        ("Remote", &rem),
        ("Branch", &br),
        ("", ""),
        w,
        cx,
    );
}

pub(super) fn open_push_up_to_modal(
    a: &mut PathFinderApp,
    w: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<PathFinderApp>,
) {
    let Some(hash) = a
        .active_tab()
        .and_then(|tab| tab.selected_commit_hash.clone())
    else {
        let msg = a.t("toast.select_commit_first").to_string();
        a.notify_toast(ToastKind::Warning, msg, cx);
        return;
    };
    let short: String = hash.chars().take(7).collect();
    let br = a
        .active_tab()
        .and_then(|t| t.status.branch.head_name.clone())
        .unwrap_or_else(|| "main".into());
    a.open_modal_with_defaults(
        ActiveModal::PushUpToCommit {
            hash,
            short_hash: short,
            force_with_lease: false,
        },
        ("Remote", "origin"),
        ("Branch", &br),
        ("", ""),
        w,
        cx,
    );
}

pub(super) fn submodule_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-submodule",
        t("menu.remote.submodule"),
        vec![
            item(
                "submod-add",
                t("menu.remote.submod_add"),
                "",
                Box::new(crate::state::PathFinderApp::open_submodules_modal),
            ),
            item(
                "submod-init",
                t("menu.remote.submod_init"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("busy.updating_submodules").to_string();
                    let ok = a.t("toast.submodules_updated").to_string();
                    a.run_async_git_op(busy, ok, |repo| repo.update_submodules(true, true), cx);
                }),
            ),
            item(
                "submod-sync",
                t("menu.remote.submod_sync"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("busy.syncing_submodules").to_string();
                    let ok = a.t("toast.submodules_synced").to_string();
                    a.run_async_git_op(busy, ok, |repo| repo.sync_submodules(true), cx);
                }),
            ),
            item(
                "submod-deinit",
                t("menu.remote.submod_deinit"),
                "",
                Box::new(crate::state::PathFinderApp::open_submodules_modal),
            ),
            item(
                "submod-reset",
                t("menu.remote.submod_reset"),
                "",
                Box::new(|a, _, cx| a.reset_submodules_async(cx)),
            ),
        ],
    )
}

pub(super) fn subtree_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    let open_subtree = || {
        Box::new(
            |a: &mut PathFinderApp,
             w: &mut gpui_kit::Window,
             cx: &mut gpui_kit::Context<PathFinderApp>| {
                a.open_modal_with_defaults(
                    ActiveModal::SubtreeManager { squash: true },
                    ("Prefix dir", "vendor/lib"),
                    ("Repository / remote", ""),
                    ("Branch / ref", "main"),
                    w,
                    cx,
                );
            },
        )
    };
    submenu(
        "sub-subtree",
        t("menu.remote.subtree"),
        vec![
            item(
                "subtree-add",
                t("menu.remote.subtree_add"),
                "",
                open_subtree(),
            ),
            item(
                "subtree-merge",
                t("menu.remote.subtree_merge"),
                "",
                open_subtree(),
            ),
            item(
                "subtree-push",
                t("menu.remote.subtree_push"),
                "",
                open_subtree(),
            ),
            item(
                "subtree-split",
                t("menu.remote.subtree_split"),
                "",
                open_subtree(),
            ),
        ],
    )
}
