use super::{CtxEntry, citem};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use pathfinder_core::platform;
use std::path::PathBuf;

pub(super) fn append_repo_tail_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    path: PathBuf,
    is_open: bool,
    favorite: bool,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let p_fav = path.clone();
    let p_grp = path.clone();
    let p_exp = path.clone();
    let p_term = path.clone();
    let p_close = path.clone();
    let p_close_others = path.clone();
    let p_copy_path = path.clone();
    let p_rm = path;

    out.extend([
        citem(
            "repo-fav",
            if favorite {
                t("ctx.repo.unfavorite")
            } else {
                t("ctx.repo.favorite")
            },
            false,
            Box::new(move |a, _, cx| {
                a.settings.toggle_favorite(&p_fav);
                a.persist_settings();
                cx.notify();
            }),
        ),
        citem(
            "repo-group",
            t("menu.repo.groups"),
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_grp, cx);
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
        CtxEntry::Separator,
        citem(
            "repo-exp",
            t("menu.repo.explorer"),
            false,
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_file_manager(&p_exp) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem(
            "repo-term",
            t("menu.repo.terminal"),
            false,
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_terminal(&p_term) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        CtxEntry::Separator,
    ]);
    if is_open {
        out.push(citem(
            "repo-close",
            t("ctx.repo.close"),
            false,
            Box::new(move |a, _, cx| a.close_repo_by_path(&p_close, cx)),
        ));
        out.push(citem(
            "repo-close-others",
            t("menu.repo.close_others"),
            false,
            Box::new(move |a, _, cx| a.close_other_tabs(&p_close_others, cx)),
        ));
    }
    out.push(citem(
        "repo-copy-path",
        t("menu.edit.copy_full"),
        false,
        Box::new(move |a, _, cx| {
            let s = p_copy_path.to_string_lossy().into_owned();
            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(s.clone()));
            let msg = a.tf("toast.copied", &[("value", &s)]);
            a.notify_toast(ToastKind::Info, msg, cx);
        }),
    ));
    out.push(citem(
        "repo-rm",
        t("ctx.repo.remove"),
        true,
        Box::new(move |a, _, cx| {
            a.close_repo_by_path(&p_rm, cx);
            a.settings.remove_repo(&p_rm);
            a.persist_settings();
            cx.notify();
        }),
    ));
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
