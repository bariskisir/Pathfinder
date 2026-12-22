use super::file_entries::{FileMenuSpec, wt_action};
use super::{CtxEntry, citem, citem_ext, csubmenu};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn append_file_extra_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    mod_key: &str,
    spec: FileMenuSpec,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let sel_path = spec.select_before_action.then(|| spec.path.clone());

    let p_cs = spec.path.clone();
    let p_del = spec.selected_paths.clone();
    let p_dir = spec
        .path
        .rsplit_once('/')
        .map(|(dir, _)| dir.to_string())
        .unwrap_or_default();
    let p_name = spec
        .path
        .rsplit_once('/')
        .map_or_else(|| spec.path.clone(), |(_, name)| name.to_string());
    let p_rel = spec.selected_paths.clone();
    let p_full = spec.selected_paths;

    out.extend([
        citem_ext(
            "f-cs",
            t("ctx.file.conflict_solver"),
            "",
            spec.any_conflict,
            false,
            Box::new(move |a, _, cx| a.open_conflict_solver(Some(p_cs.clone()), cx)),
        ),
        csubmenu(
            "f-resolve",
            t("menu.local.resolve"),
            vec![
                citem_ext(
                    "f-mark-resolved",
                    t("menu.local.mark_resolved"),
                    "",
                    spec.any_conflict,
                    false,
                    wt_action(sel_path.clone(), |a, _, cx| {
                        a.mark_conflict_resolved_selected(cx);
                    }),
                ),
                CtxEntry::Separator,
                citem_ext(
                    "f-ours",
                    t("menu.local.resolve_ours"),
                    "",
                    spec.any_conflict,
                    false,
                    wt_action(sel_path.clone(), |a, _, cx| {
                        a.resolve_selected_conflict_side(false, cx);
                    }),
                ),
                citem_ext(
                    "f-theirs",
                    t("menu.local.resolve_theirs"),
                    "",
                    spec.any_conflict,
                    false,
                    wt_action(sel_path.clone(), |a, _, cx| {
                        a.resolve_selected_conflict_side(true, cx);
                    }),
                ),
                citem_ext(
                    "f-recreate-conflict",
                    t("menu.local.recreate_conflict"),
                    "",
                    spec.any_tracked,
                    false,
                    wt_action(sel_path.clone(), |a, _, cx| {
                        a.recreate_conflict_selected(cx);
                    }),
                ),
                CtxEntry::Separator,
                citem(
                    "f-rerere",
                    t("menu.local.rerere"),
                    false,
                    Box::new(PathFinderApp::open_rerere_manager),
                ),
            ],
        ),
        CtxEntry::Separator,
    ]);

    if spec.is_log_graph {
        out.extend([
            citem_ext(
                "f-toggle-assume",
                t("menu.local.toggle_assume_unchanged"),
                "",
                spec.any_tracked,
                false,
                wt_action(sel_path.clone(), |a, _, cx| {
                    a.toggle_assume_unchanged_selected(cx);
                }),
            ),
            citem_ext(
                "f-toggle-skip",
                t("menu.local.toggle_skip_worktree"),
                "",
                spec.any_tracked,
                false,
                wt_action(sel_path.clone(), |a, _, cx| {
                    a.toggle_skip_worktree_selected(cx);
                }),
            ),
        ]);
    }

    out.extend([
        citem_ext(
            "f-disc",
            t("menu.local.discard"),
            format!("{mod_key}+Z"),
            spec.can_discard,
            false,
            wt_action(sel_path.clone(), |a, _, cx| a.confirm_discard_selected(cx)),
        ),
        citem_ext(
            "f-rmc",
            t("menu.local.rm_cached"),
            format!("{mod_key}+-"),
            spec.any_tracked,
            false,
            wt_action(sel_path, |a, _, cx| a.remove_selected_from_index(cx)),
        ),
        citem_ext(
            "f-del",
            t("menu.local.delete_file"),
            "Delete",
            true,
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteFileConfirm {
                    paths: p_del.clone(),
                };
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "f-cname",
            t("menu.edit.copy_name"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(p_name.clone()));
                let msg = a.tf("toast.copied", &[("value", &p_name)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem_ext(
            "f-cfull",
            t("ctx.repo.copy_path"),
            "Alt+Insert",
            true,
            false,
            Box::new(move |a, _, cx| {
                if let Some(tab) = a.active_tab() {
                    let full = p_full
                        .iter()
                        .map(|rel| tab.repo.root().join(rel).to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("\n");
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(full.clone()));
                    let msg = a.tf("toast.copied", &[("value", &full)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                }
            }),
        ),
        citem_ext(
            "f-crel",
            t("ctx.file.copy_rel_path"),
            "Alt+Shift+Insert",
            true,
            false,
            Box::new(move |a, _, cx| {
                let joined = p_rel.join("\n");
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(joined.clone()));
                let msg = a.tf("toast.copied", &[("value", &joined)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);

    if !spec.is_log_graph {
        out.extend([
            CtxEntry::Separator,
            citem_ext(
                "f-sel-dir",
                t("menu.edit.select_directory"),
                "",
                true,
                false,
                Box::new(move |a, _, cx| {
                    a.select_directory((!p_dir.is_empty()).then_some(p_dir.clone()), cx);
                }),
            ),
            citem_ext(
                "f-sel-root",
                t("menu.edit.select_repo_root"),
                "",
                true,
                false,
                Box::new(|a, _, cx| a.select_directory(None, cx)),
            ),
        ]);
    }
}
