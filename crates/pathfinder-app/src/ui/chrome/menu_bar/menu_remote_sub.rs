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
                "submod-activate",
                t("menu.remote.submod_activate"),
                "",
                Box::new(crate::state::PathFinderApp::open_submodules_modal),
            ),
            item(
                "submod-unregister",
                t("menu.remote.submod_unregister"),
                "",
                Box::new(crate::state::PathFinderApp::open_submodules_modal),
            ),
            item(
                "submod-changes",
                t("menu.remote.submod_changes"),
                "",
                Box::new(|a, _, cx| {
                    let title = a.t("menu.remote.submod_changes").to_string();
                    let busy = a.t("busy.loading_submodules").to_string();
                    a.run_tool_output_query(
                        title,
                        busy,
                        |repo| {
                            let changes = repo.list_submodule_changes(None)?;
                            if changes.is_empty() {
                                Ok("No submodule changes in the working tree.".to_string())
                            } else {
                                Ok(changes
                                    .into_iter()
                                    .map(|c| {
                                        format!(
                                            "{} ({} -> {})\n{}",
                                            c.path,
                                            c.old_oid.unwrap_or_default(),
                                            c.new_oid.unwrap_or_default(),
                                            c.commits_summary
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join("\n\n"))
                            }
                        },
                        cx,
                    );
                }),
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
            item(
                "subtree-reset",
                t("menu.remote.subtree_reset"),
                "",
                open_subtree(),
            ),
            item(
                "subtree-list",
                t("menu.remote.subtree_list"),
                "",
                Box::new(|a, _, cx| {
                    let title = a.t("menu.remote.subtree_list").to_string();
                    let busy = a.t("busy.loading_subtrees").to_string();
                    a.run_tool_output_query(
                        title,
                        busy,
                        |repo| {
                            let entries = repo.list_subtrees()?;
                            if entries.is_empty() {
                                Ok("No git-subtree prefixes discovered in history.".to_string())
                            } else {
                                Ok(entries
                                    .into_iter()
                                    .map(|e| {
                                        format!(
                                            "{}  ({})",
                                            e.prefix,
                                            e.commit.unwrap_or_else(|| "unknown".to_string())
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join("\n"))
                            }
                        },
                        cx,
                    );
                }),
            ),
        ],
    )
}
