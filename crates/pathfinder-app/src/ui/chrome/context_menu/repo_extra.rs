use super::{CtxEntry, citem, citem_ext, csubmenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use std::path::PathBuf;

pub(super) fn append_repo_tail_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    path: PathBuf,
    name: String,
    is_open: bool,
    favorite: bool,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let current_group = app
        .settings
        .recent_repos
        .iter()
        .find(|r| r.path == path)
        .and_then(|r| r.group.clone())
        .unwrap_or_else(|| "Repositories".to_string());

    let mut move_items: Vec<CtxEntry> = app
        .settings
        .repo_groups
        .iter()
        .enumerate()
        .map(|(i, grp)| {
            let g_name = grp.name.clone();
            let p_assign = path.clone();
            let label = if grp.name == current_group {
                format!("✓ {}", grp.name)
            } else {
                grp.name.clone()
            };
            citem(
                format!("repo-move-grp-{i}"),
                label,
                false,
                Box::new(move |a, _, cx| {
                    a.settings.assign_repo_group(&p_assign, &g_name);
                    a.persist_settings();
                    cx.notify();
                }),
            )
        })
        .collect();
    move_items.push(CtxEntry::Separator);
    move_items.push(citem(
        "repo-move-manage",
        t("menu.repo.groups"),
        false,
        Box::new(|a, w, cx| {
            a.open_modal_with_defaults(
                ActiveModal::RepoGroupsManager,
                ("Group name", ""),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }),
    ));

    let p_fav = path.clone();
    let p_rename = path.clone();
    let p_rm = path.clone();
    let p_copy_path = path;

    out.extend([
        csubmenu("repo-move-to", t("ctx.repo.move_to"), move_items),
        citem(
            "repo-fav",
            if favorite {
                t("ctx.repo.unmark_favorite")
            } else {
                t("ctx.repo.mark_favorite")
            },
            false,
            Box::new(move |a, _, cx| {
                a.settings.toggle_favorite(&p_fav);
                a.persist_settings();
                cx.notify();
            }),
        ),
        citem_ext(
            "repo-rename",
            t("ctx.repo.rename"),
            "F2",
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RenameRepo {
                        path: p_rename.clone(),
                    },
                    ("Name", &name),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem_ext(
            "repo-rm",
            t("ctx.repo.remove_item"),
            "Delete",
            true,
            false,
            Box::new(move |a, _, cx| {
                a.close_repo_by_path(&p_rm, cx);
                a.settings.remove_repo(&p_rm);
                a.persist_settings();
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "repo-copy-path",
            t("ctx.repo.copy_path"),
            "Alt+Insert",
            true,
            false,
            Box::new(move |a, _, cx| {
                let s = p_copy_path.to_string_lossy().into_owned();
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(s.clone()));
                let msg = a.tf("toast.copied", &[("value", &s)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);

    if is_open {
        out.push(CtxEntry::Separator);
        out.push(citem_ext(
            "repo-settings",
            t("ctx.repo.settings"),
            "Alt+Return",
            true,
            false,
            Box::new(PathFinderApp::open_repo_settings_modal),
        ));
    }
}

pub(super) fn build_repo_group_entries(
    app: &PathFinderApp,
    name: String,
    expanded: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let g_tog = name.clone();
    let g_del = name.clone();
    let is_default = name == "Repositories";
    let mut out = vec![
        citem(
            "grp-tog",
            if expanded {
                t("ctx.group.collapse")
            } else {
                t("ctx.group.expand")
            },
            false,
            Box::new(move |a, _, cx| {
                a.settings.toggle_repo_group(&g_tog);
                a.persist_settings();
                cx.notify();
            }),
        ),
        citem(
            "grp-mgr",
            t("menu.repo.groups"),
            false,
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RepoGroupsManager,
                    ("Group name", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
    ];
    if !is_default {
        out.push(CtxEntry::Separator);
        out.push(citem(
            "grp-del",
            t("ctx.group.delete"),
            true,
            Box::new(move |a, _, cx| {
                a.settings.remove_repo_group(&g_del);
                a.persist_settings();
                cx.notify();
            }),
        ));
    }
    out
}
