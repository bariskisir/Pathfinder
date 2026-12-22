use super::menu_local_lfs::patch_archive_submenu;
use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_core::Perspective;

pub(super) fn build_query_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "q-open",
            t("menu.query.open"),
            "",
            Box::new(|a, _, cx| a.open_selected_file_default(cx)),
        ),
        item(
            "q-show-changes",
            t("menu.query.show_changes"),
            "F4",
            Box::new(|a, _, cx| a.open_file_compare(None, cx)),
        ),
        MenuEntry::Separator,
        item(
            "q-conflict-solver",
            t("menu.local.conflict_solver"),
            format!("{mod_key}+Alt+C"),
            Box::new(|a, _, cx| a.open_conflict_solver(None, cx)),
        ),
        MenuEntry::Separator,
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
            "q-investigate",
            t("menu.query.investigate"),
            format!("{mod_key}+Alt+I"),
            Box::new(|a, w, cx| a.open_investigate_view(None, w, cx)),
        ),
        item(
            "q-grep",
            t("menu.query.grep"),
            format!("{mod_key}+Shift+G"),
            Box::new(crate::state::PathFinderApp::open_grep_search),
        ),
        MenuEntry::Separator,
        item(
            "q-reflog",
            t("menu.query.reflog"),
            format!("{mod_key}+Alt+R"),
            Box::new(|a, _, cx| a.open_reflog(cx)),
        ),
        item(
            "q-compare",
            t("menu.query.compare"),
            "",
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
    ]
}

pub(super) fn build_tools_menu(app: &PathFinderApp) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        item(
            "t-open-file",
            t("menu.tools.open_file"),
            "",
            Box::new(|a, _, cx| a.open_selected_file_default(cx)),
        ),
        item(
            "t-exp",
            t("menu.tools.explorer"),
            "",
            Box::new(|a, _, cx| a.open_repo_in_explorer(cx)),
        ),
        item(
            "t-term",
            t("menu.tools.terminal"),
            "",
            Box::new(|a, _, cx| a.open_in_terminal(cx)),
        ),
        item(
            "t-pwsh",
            t("menu.tools.powershell"),
            "",
            Box::new(|a, _, cx| a.open_in_powershell(cx)),
        ),
        item(
            "t-gitbash",
            t("menu.tools.git_shell"),
            "",
            Box::new(|a, _, cx| a.open_in_git_bash(cx)),
        ),
        item(
            "t-reveal",
            t("menu.tools.reveal_explorer"),
            "",
            Box::new(|a, _, cx| a.reveal_selected_in_explorer(cx)),
        ),
        item(
            "t-edit",
            t("menu.tools.edit_file"),
            "",
            Box::new(|a, _, cx| a.open_selected_file_in_editor(cx)),
        ),
    ];

    if !app.settings.external_tools.is_empty() {
        out.push(MenuEntry::Separator);
        for (idx, tool) in app.settings.external_tools.clone().into_iter().enumerate() {
            let label = app.tf("menu.tools.external_item", &[("name", &tool.name)]);
            out.push(item(
                format!("ext-{idx}"),
                label,
                "",
                Box::new(move |a, _, cx| a.launch_external_tool(&tool, cx)),
            ));
        }
    }

    out.push(MenuEntry::Separator);
    out.push(item(
        "t-git-ver",
        t("menu.tools.git_version"),
        "",
        Box::new(|a, _, cx| {
            let title = a.t("menu.tools.git_version").to_string();
            let busy = title.clone();
            a.run_tool_output_query(
                title,
                busy,
                pathfinder_git::GitRepository::git_version_output,
                cx,
            );
        }),
    ));
    out.push(item(
        "t-lfs-ver",
        t("menu.tools.git_lfs_version"),
        "",
        Box::new(|a, _, cx| {
            let title = a.t("menu.tools.git_lfs_version").to_string();
            let busy = title.clone();
            a.run_tool_output_query(
                title,
                busy,
                pathfinder_git::GitRepository::git_lfs_version_output,
                cx,
            );
        }),
    ));
    out.push(item(
        "t-cfg-origin",
        t("menu.tools.git_config_origin"),
        "",
        Box::new(|a, _, cx| {
            let title = a.t("menu.tools.git_config_origin").to_string();
            let busy = title.clone();
            a.run_tool_output_query(
                title,
                busy,
                |repo| {
                    let entries = repo.git_config_list_with_origin()?;
                    Ok(entries
                        .into_iter()
                        .map(|e| format!("{:<36}  {} = {}", e.scope_origin, e.key, e.value))
                        .collect::<Vec<_>>()
                        .join("\n"))
                },
                cx,
            );
        }),
    ));
    out.push(MenuEntry::Separator);
    out.push(patch_archive_submenu(app));
    out.push(submenu(
        "sub-maint",
        t("menu.tools.maintenance"),
        vec![
            item(
                "t-gc-dlg",
                t("menu.tools.gc_options"),
                "",
                Box::new(|a, _, cx| {
                    a.open_menu = None;
                    a.modal = ActiveModal::GarbageCollection {
                        aggressive: false,
                        prune_now: false,
                    };
                    cx.notify();
                }),
            ),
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
        ],
    ));
    out
}
