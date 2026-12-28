use super::{CtxEntry, citem, citem_ext, citem_indented};
use crate::foundation::platform;
use crate::state::{Integration, PathFinderApp, ToastKind};
use std::path::PathBuf;

pub(in crate::ui::chrome::context_menu) fn build_worktree_entries(
    app: &PathFinderApp,
    path: PathBuf,
    name: String,
    branch: Option<String>,
    is_locked: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let p_iso = path.clone();
    let p_open = path.clone();
    let p_win = path.clone();
    let p_exp = path.clone();
    let p_term = path.clone();
    let p_code = path.clone();
    let p_copy = path.clone();
    let p_lock = path.clone();
    let p_rm = path;

    let mut out = vec![
        CtxEntry::Header(name),
        citem(
            "wt-isolate",
            t("ctx.worktree.only_this"),
            false,
            Box::new(move |a, _, cx| a.isolate_agent_worktrees(std::slice::from_ref(&p_iso), cx)),
        ),
        CtxEntry::Separator,
        citem("wt-open", t("ctx.repo.open"), false, Box::new(move |a, _, cx| a.open_repo_bookmark(&p_open, cx))),
        citem(
            "wt-open-new-win",
            t("ctx.repo.open_new_window"),
            false,
            Box::new(move |a, w, cx| {
                a.open_repository_in_new_window(p_win.clone(), w, cx);
            }),
        ),
        CtxEntry::GroupLabel(t("ctx.repo.open_section")),
        citem_indented(
            "wt-exp",
            t("ctx.repo.open_explorer"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_file_manager(&p_exp) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "wt-term",
            t("ctx.repo.open_terminal"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_terminal(&p_term) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "wt-vscode",
            t("ctx.repo.open_vscode"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_vscode(&p_code) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem(
            "wt-copy-path",
            t("ctx.repo.copy_path"),
            false,
            Box::new(move |a, _, cx| {
                let s = p_copy.to_string_lossy().into_owned();
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(s.clone()));
                let msg = a.tf("toast.copied", &[("value", &s)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ];

    if let Some(br) = branch {
        let br_mg = br.clone();
        let br_rb = br;
        out.extend([
            CtxEntry::Separator,
            citem(
                "wt-merge",
                t("ctx.common.merge"),
                false,
                Box::new(move |a, w, cx| a.open_integration(Integration::Merge, &br_mg, w, cx)),
            ),
            citem(
                "wt-rebase",
                t("ctx.common.rebase"),
                false,
                Box::new(move |a, w, cx| a.open_integration(Integration::Rebase, &br_rb, w, cx)),
            ),
        ]);
    }

    out.extend([
        CtxEntry::Separator,
        citem(
            "wt-lock",
            if is_locked { t("ctx.worktree.unlock") } else { t("ctx.worktree.lock") },
            false,
            Box::new(move |a, _, cx| a.set_agent_worktree_locked(p_lock.clone(), !is_locked, cx)),
        ),
        citem_ext(
            "wt-remove",
            t("common.remove"),
            "",
            !is_locked,
            true,
            Box::new(move |a, w, cx| a.open_remove_worktree(Some(p_rm.clone()), w, cx)),
        ),
    ]);

    out
}

pub(in crate::ui::chrome::context_menu) fn build_worktree_folder_entries(
    app: &PathFinderApp,
    key: String,
    label: String,
    expanded: bool,
    descendants: Vec<PathBuf>,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let d_iso = descendants.clone();
    let d_sel = descendants.clone();
    let d_desel = descendants;
    let k_tog = key;

    vec![
        CtxEntry::Header(format!("{label}/")),
        citem(
            "wtf-isolate",
            t("ctx.worktree.only_folder"),
            false,
            Box::new(move |a, _, cx| a.isolate_agent_worktrees(&d_iso, cx)),
        ),
        citem(
            "wtf-select-all",
            t("ctx.worktree.select_folder"),
            false,
            Box::new(move |a, _, cx| a.set_agent_worktrees(&d_sel, true, cx)),
        ),
        citem(
            "wtf-deselect-all",
            t("ctx.worktree.deselect_folder"),
            false,
            Box::new(move |a, _, cx| a.set_agent_worktrees(&d_desel, false, cx)),
        ),
        CtxEntry::Separator,
        citem(
            "wtf-toggle",
            if expanded { t("ctx.group.collapse") } else { t("ctx.group.expand") },
            false,
            Box::new(move |a, _, cx| a.toggle_agent_worktree_folder(&k_tog, cx)),
        ),
        citem(
            "wtf-expand-all",
            t("ctx.worktree.expand_all"),
            false,
            Box::new(|a, _, cx| a.set_all_agent_worktree_folders_expanded(true, cx)),
        ),
        citem(
            "wtf-collapse-all",
            t("ctx.worktree.collapse_all"),
            false,
            Box::new(|a, _, cx| a.set_all_agent_worktree_folders_expanded(false, cx)),
        ),
    ]
}
