use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn rebase_submenu(app: &PathFinderApp, mod_key: &str) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-rebase",
        t("menu.branch.rebase_menu"),
        vec![
            item(
                "rebase",
                t("menu.branch.rebase"),
                format!("{mod_key}+D"),
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::RebaseBranch {
                            autostash: true,
                            rebase_merges: false,
                        },
                        ("Onto", "main"),
                        ("Upstream (optional)", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            item(
                "rebase-to-head",
                t("menu.branch.rebase_to_head"),
                "",
                Box::new(|a, w, cx| {
                    let br = a
                        .active_tab()
                        .and_then(|t| {
                            t.selected_branch
                                .clone()
                                .or_else(|| t.status.branch.head_name.clone())
                        })
                        .unwrap_or_default();
                    a.open_modal_with_defaults(
                        ActiveModal::RebaseToHead { autostash: true },
                        ("Branch", &br),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            item(
                "rebase-interactive",
                t("menu.branch.irebase"),
                "",
                Box::new(|a, _, cx| {
                    let base = a.default_interactive_rebase_base();
                    a.open_interactive_rebase(base, cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "rebase-step",
                t("menu.branch.rebase_step"),
                "",
                Box::new(|a, _, cx| a.rebase_step_async(cx)),
            ),
            item(
                "rebase-cont",
                t("banner.continue"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.continue").to_string();
                    let ok = a.t("toast.rebase_continued").to_string();
                    a.run_async_git_op(busy, ok, |r| r.rebase_continue(), cx);
                }),
            ),
            item(
                "rebase-skip",
                t("banner.skip"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.skip").to_string();
                    let ok = a.t("toast.rebase_continued").to_string();
                    a.run_async_git_op(busy, ok, |r| r.rebase_skip(), cx);
                }),
            ),
            item(
                "rebase-abort",
                t("banner.abort"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.abort").to_string();
                    let ok = a.t("toast.rebase_aborted").to_string();
                    a.run_async_git_op(busy, ok, |r| r.rebase_abort(), cx);
                }),
            ),
        ],
    )
}

pub(super) fn bisect_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-bisect",
        t("menu.branch.bisect_menu"),
        vec![
            item(
                "bisect-start",
                t("menu.query.bisect"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::BisectDialog,
                        ("Bad", "HEAD"),
                        ("Good", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            MenuEntry::Separator,
            item(
                "bisect-good",
                t("banner.bisect_good"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.bisect_good").to_string();
                    a.run_async_git_op_message(
                        busy,
                        ToastKind::Info,
                        |r| r.bisect_good(None).map(|o| o.message),
                        cx,
                    );
                }),
            ),
            item(
                "bisect-bad",
                t("banner.bisect_bad"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.bisect_bad").to_string();
                    a.run_async_git_op_message(
                        busy,
                        ToastKind::Info,
                        |r| r.bisect_bad(None).map(|o| o.message),
                        cx,
                    );
                }),
            ),
            item(
                "bisect-skip",
                t("banner.skip"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.skip").to_string();
                    a.run_async_git_op_message(
                        busy,
                        ToastKind::Info,
                        |r| r.bisect_skip().map(|o| o.message),
                        cx,
                    );
                }),
            ),
            item(
                "bisect-reset",
                t("banner.reset_bisect"),
                "",
                Box::new(|a, _, cx| {
                    let busy = a.t("banner.reset_bisect").to_string();
                    let ok = a.t("toast.bisect_reset").to_string();
                    a.run_async_git_op(busy, ok, |r| r.bisect_reset(), cx);
                }),
            ),
        ],
    )
}
