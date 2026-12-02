use super::{CtxEntry, citem};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn append_file_extra_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    path: String,
    selected_paths: Vec<String>,
    is_untracked: bool,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let p_ign = path.clone();
    let p_hist = path.clone();
    let p_blm = path;
    let p_rel = selected_paths.clone();
    let p_full = selected_paths;

    if !is_untracked {
        out.extend([
            citem(
                "f-hist",
                t("menu.query.file_history"),
                false,
                Box::new(move |a, _, cx| a.open_file_history(Some(p_hist.clone()), cx)),
            ),
            citem(
                "f-blm",
                t("menu.query.blame"),
                false,
                Box::new(move |a, _, cx| a.open_blame(Some(p_blm.clone()), None, cx)),
            ),
            CtxEntry::Separator,
        ]);
    }
    out.extend([
        citem(
            "f-ign",
            t("menu.local.ignore"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::AddIgnoreRule {
                        local_exclude: false,
                    },
                    ("Pattern", &p_ign),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "f-edit-ign",
            t("menu.local.edit_ignore"),
            false,
            Box::new(|a, w, cx| a.open_edit_ignore_file_modal(false, w, cx)),
        ),
        citem(
            "f-au",
            t("menu.local.assume_unchanged"),
            false,
            Box::new(|a, _, cx| a.set_assume_unchanged_selected(true, cx)),
        ),
        citem(
            "f-au-off",
            t("menu.local.clear_assume_unchanged"),
            false,
            Box::new(|a, _, cx| a.set_assume_unchanged_selected(false, cx)),
        ),
        citem(
            "f-sw",
            t("menu.local.skip_worktree"),
            false,
            Box::new(|a, _, cx| a.set_skip_worktree_selected(true, cx)),
        ),
        citem(
            "f-sw-off",
            t("menu.local.clear_skip_worktree"),
            false,
            Box::new(|a, _, cx| a.set_skip_worktree_selected(false, cx)),
        ),
        citem(
            "f-rmc",
            t("menu.local.rm_cached"),
            false,
            Box::new(|a, _, cx| a.remove_selected_from_index(cx)),
        ),
        CtxEntry::Separator,
        citem(
            "f-crel",
            t("menu.edit.copy_rel"),
            false,
            Box::new(move |a, _, cx| {
                let joined = p_rel.join("\n");
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(joined.clone()));
                let msg = a.tf("toast.copied", &[("value", &joined)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem(
            "f-cfull",
            t("menu.edit.copy_full"),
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
        citem(
            "f-exp",
            t("menu.repo.explorer"),
            false,
            Box::new(|a, _, cx| a.open_in_explorer(cx)),
        ),
    ]);
}
