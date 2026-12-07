use super::{CtxEntry, citem};
use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};
use pathfinder_git::MergeMode;
use pathfinder_git::ResetMode;

pub(super) fn build_tag_entries(app: &PathFinderApp, name: String) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (t_co, t_mg, t_br, t_push) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (t_flt, t_rst) = (name.clone(), name.clone());
    let (t_cmp, t_cpy, t_del, t_rdel) = (name.clone(), name.clone(), name.clone(), name.clone());
    let default_remote = app
        .active_tab()
        .and_then(|t| t.remotes.first().map(|r| r.name.clone()))
        .unwrap_or_else(|| "origin".to_string());

    vec![
        CtxEntry::Header(name),
        CtxEntry::Separator,
        citem(
            "tag-co",
            t("ctx.tag.checkout"),
            false,
            Box::new(move |a, _, cx| a.checkout_ref(&t_co, cx)),
        ),
        citem(
            "tag-mg",
            t("ctx.branch.merge_into_current"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::MergeBranch {
                        mode: MergeMode::Default,
                        no_commit: false,
                    },
                    ("Branch", &t_mg),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "tag-br",
            t("ctx.branch.create_from"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateBranch,
                    ("Branch", ""),
                    ("Start", &t_br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "tag-push",
            t("ctx.tag.push"),
            false,
            Box::new(move |a, _, cx| a.push_tag_to_origin(&t_push, cx)),
        ),
        citem(
            "tag-log",
            t("ctx.branch.filter_log"),
            false,
            Box::new(move |a, _, cx| {
                a.set_perspective(pathfinder_core::Perspective::LogGraph, cx);
                a.set_log_ref_scope(LogRefScope::SelectedRef(t_flt.clone()), cx);
            }),
        ),
        citem(
            "tag-rst",
            t("menu.local.reset"),
            true,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: t_rst.clone(),
                        mode: ResetMode::Mixed,
                    },
                    ("Ref", &t_rst),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "tag-cmp",
            t("ctx.branch.compare_head"),
            false,
            Box::new(move |a, _, cx| a.run_compare_refs(t_cmp.clone(), "HEAD".into(), cx)),
        ),
        citem(
            "tag-copy-name",
            t("ctx.tag.copy_name"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(t_cpy.clone()));
                let msg = a.tf("toast.copied", &[("value", &t_cpy)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        CtxEntry::Separator,
        citem(
            "tag-del",
            t("ctx.tag.delete"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteTagConfirm {
                    name: t_del.clone(),
                };
                cx.notify();
            }),
        ),
        citem(
            "tag-del-remote",
            t("ctx.tag.delete_remote"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteRemoteTagConfirm {
                    remote: default_remote.clone(),
                    name: t_rdel.clone(),
                };
                cx.notify();
            }),
        ),
    ]
}
