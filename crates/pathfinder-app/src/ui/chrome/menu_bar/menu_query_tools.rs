use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_core::Perspective;

pub(super) fn build_query_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "q-log",
            t("menu.query.log"),
            format!("{mod_key}+L"),
            Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
        ),
        item(
            "q-file-hist",
            t("menu.query.file_history"),
            format!("{mod_key}+Shift+L"),
            Box::new(|a, _, cx| a.open_file_history(None, cx)),
        ),
        item(
            "q-blame",
            t("menu.query.blame"),
            format!("{mod_key}+Shift+B"),
            Box::new(|a, _, cx| a.open_blame(None, None, cx)),
        ),
        item(
            "q-grep",
            t("menu.query.grep"),
            format!("{mod_key}+Shift+G"),
            Box::new(|a, w, cx| a.open_grep_search(w, cx)),
        ),
        item(
            "q-reflog",
            t("menu.query.reflog"),
            format!("{mod_key}+Alt+R"),
            Box::new(|a, _, cx| a.open_reflog(cx)),
        ),
        item(
            "q-compare",
            t("menu.query.compare"),
            "F4",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CompareRefs,
                    ("Base", "HEAD~1"),
                    ("Target", "HEAD"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        MenuEntry::Separator,
        item(
            "q-bisect",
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
    ]
}

pub(super) fn build_tools_menu(app: &PathFinderApp) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        item(
            "t-term",
            t("menu.tools.terminal"),
            "",
            Box::new(|a, _, cx| a.open_in_terminal(cx)),
        ),
        item(
            "t-exp",
            t("menu.tools.explorer"),
            "",
            Box::new(|a, _, cx| a.open_in_explorer(cx)),
        ),
        MenuEntry::Separator,
    ];
    for (idx, tool) in app.settings.external_tools.clone().into_iter().enumerate() {
        let label = app.tf("menu.tools.external_item", &[("name", &tool.name)]);
        out.push(item(
            format!("ext-{idx}"),
            label,
            "",
            Box::new(move |a, _, cx| a.launch_external_tool(&tool, cx)),
        ));
    }
    out.extend([
        MenuEntry::Separator,
        item(
            "t-gc",
            t("menu.tools.gc"),
            "",
            Box::new(|a, _, cx| {
                let busy = a.t("busy.gc").to_string();
                let ok = a.t("toast.gc_done").to_string();
                a.run_async_git_op(busy, ok, |repo| repo.gc().map(|_| ()), cx);
            }),
        ),
        item(
            "t-gc-agg",
            t("menu.tools.gc_aggressive"),
            "",
            Box::new(|a, _, cx| {
                let busy = a.t("busy.gc_aggressive").to_string();
                let ok = a.t("toast.gc_aggressive_done").to_string();
                a.run_async_git_op(busy, ok, |repo| repo.gc_aggressive().map(|_| ()), cx);
            }),
        ),
        item(
            "t-prune",
            t("menu.tools.prune"),
            "",
            Box::new(|a, _, cx| {
                let busy = a.t("busy.prune").to_string();
                let ok = a.t("toast.prune_done").to_string();
                a.run_async_git_op(busy, ok, |repo| repo.prune().map(|_| ()), cx);
            }),
        ),
        item(
            "t-fsck",
            t("menu.tools.fsck"),
            "",
            Box::new(|a, _, cx| {
                let busy = a.t("busy.fsck").to_string();
                let ok = a.t("toast.fsck_done").to_string();
                a.run_async_git_op(busy, ok, |repo| repo.fsck().map(|_| ()), cx);
            }),
        ),
    ]);
    out
}
