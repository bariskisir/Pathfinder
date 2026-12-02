use super::{CtxEntry, citem};
use crate::state::{PathFinderApp, ToastKind};
use pathfinder_core::platform;

pub(super) fn build_directory_entries(
    app: &PathFinderApp,
    rel_path: String,
    name: String,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let d_sel = (!rel_path.is_empty()).then_some(rel_path.clone());
    let d_stg = rel_path.clone();
    let d_ustg = rel_path.clone();
    let d_disc = rel_path.clone();
    let d_exp = rel_path.clone();
    let d_term = rel_path.clone();
    let d_copy = rel_path;

    vec![
        CtxEntry::Header(name),
        CtxEntry::Separator,
        citem(
            "dir-filter",
            t("ctx.dir.filter"),
            false,
            Box::new(move |a, _, cx| a.select_directory(d_sel.clone(), cx)),
        ),
        citem(
            "dir-stage",
            t("ctx.dir.stage_all"),
            false,
            Box::new(move |a, _, cx| a.stage_directory(&d_stg, cx)),
        ),
        citem(
            "dir-unstage",
            t("ctx.dir.unstage_all"),
            false,
            Box::new(move |a, _, cx| a.unstage_directory(&d_ustg, cx)),
        ),
        citem(
            "dir-discard",
            t("ctx.dir.discard_all"),
            true,
            Box::new(move |a, _, cx| a.confirm_discard_directory(&d_disc, cx)),
        ),
        CtxEntry::Separator,
        citem(
            "dir-exp",
            t("menu.repo.explorer"),
            false,
            Box::new(move |a, _, cx| {
                if let Some(tab) = a.active_tab() {
                    let p = if d_exp.is_empty() {
                        tab.repo.root().to_path_buf()
                    } else {
                        tab.repo.root().join(&d_exp)
                    };
                    if let Err(e) = platform::open_in_file_manager(&p) {
                        a.notify_toast(ToastKind::Error, e.to_string(), cx);
                    }
                }
            }),
        ),
        citem(
            "dir-term",
            t("menu.repo.terminal"),
            false,
            Box::new(move |a, _, cx| {
                if let Some(tab) = a.active_tab() {
                    let p = if d_term.is_empty() {
                        tab.repo.root().to_path_buf()
                    } else {
                        tab.repo.root().join(&d_term)
                    };
                    if let Err(e) = platform::open_in_terminal(&p) {
                        a.notify_toast(ToastKind::Error, e.to_string(), cx);
                    }
                }
            }),
        ),
        citem(
            "dir-copy",
            t("menu.edit.copy_rel"),
            false,
            Box::new(move |a, _, cx| {
                let txt = if d_copy.is_empty() {
                    ".".to_string()
                } else {
                    d_copy.clone()
                };
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(txt.clone()));
                let msg = a.tf("toast.copied", &[("value", &txt)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]
}
