use super::{CtxEntry, citem};
use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};
use pathfinder_git::MergeMode;

pub(super) fn build_remote_branch_entries(app: &PathFinderApp, name: String) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (r_co, r_mg, r_rb, r_new) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (r_cmp, r_flt, r_cpy, r_del) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (r_rst, r_push) = (name.clone(), name.clone());

    vec![
        CtxEntry::Header(name),
        CtxEntry::Separator,
        citem(
            "rbr-co",
            t("ctx.branch.checkout_tracking"),
            false,
            Box::new(move |a, _, cx| a.checkout_remote_branch(&r_co, cx)),
        ),
        citem(
            "rbr-mg",
            t("ctx.branch.merge_into_current"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::MergeBranch {
                        mode: MergeMode::Default,
                        no_commit: false,
                    },
                    ("Branch", &r_mg),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "rbr-rb",
            t("ctx.branch.rebase_onto"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RebaseBranch {
                        autostash: true,
                        rebase_merges: false,
                    },
                    ("Onto", &r_rb),
                    ("Upstream", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "rbr-new",
            t("ctx.branch.create_from"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateBranch,
                    ("Branch", ""),
                    ("Start", &r_new),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "rbr-cmp",
            t("ctx.branch.compare_head"),
            false,
            Box::new(move |a, _, cx| a.run_compare_refs(r_cmp.clone(), "HEAD".into(), cx)),
        ),
        citem(
            "rbr-filter-log",
            t("ctx.branch.filter_log"),
            false,
            Box::new(move |a, _, cx| {
                a.set_perspective(pathfinder_core::Perspective::LogGraph, cx);
                a.set_log_ref_scope(LogRefScope::SelectedRef(r_flt.clone()), cx);
            }),
        ),
        citem(
            "rbr-push-to",
            t("menu.remote.push_to"),
            false,
            Box::new(move |a, w, cx| {
                let (rem, br) = r_push.split_once('/').unwrap_or(("origin", &r_push));
                a.open_modal_with_defaults(
                    ActiveModal::PushTo {
                        force_with_lease: false,
                        force: false,
                        push_tags: false,
                    },
                    ("Remote", rem),
                    ("Branch", br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "rbr-rst",
            t("menu.local.reset"),
            true,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: r_rst.clone(),
                        mode: pathfinder_git::ResetMode::Mixed,
                    },
                    ("Ref", &r_rst),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "rbr-copy-name",
            t("ctx.branch.copy_name"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(r_cpy.clone()));
                let msg = a.tf("toast.copied", &[("value", &r_cpy)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        CtxEntry::Separator,
        citem(
            "rbr-del",
            t("ctx.branch.delete_remote"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteBranchConfirm {
                    name: r_del.clone(),
                    is_remote: true,
                    force: false,
                };
                cx.notify();
            }),
        ),
    ]
}

pub(super) fn append_local_branch_tail(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    name: String,
    is_current: bool,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let (b_push, b_tag, b_cmp, b_del) = (name.clone(), name.clone(), name.clone(), name);

    out.extend([
        citem(
            "br-push",
            t("menu.remote.push_to"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::PushTo {
                        force_with_lease: false,
                        force: false,
                        push_tags: false,
                    },
                    ("Remote", "origin"),
                    ("Branch", &b_push),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-tag",
            t("menu.branch.tag"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateTag {
                        target: Some(b_tag.clone()),
                        annotated: true,
                        gpg_sign: false,
                    },
                    ("Tag", ""),
                    ("Message", ""),
                    ("Target", &b_tag),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-cmp",
            t("ctx.branch.compare_head"),
            false,
            Box::new(move |a, _, cx| a.run_compare_refs(b_cmp.clone(), "HEAD".into(), cx)),
        ),
    ]);
    if !is_current {
        out.push(CtxEntry::Separator);
        out.push(citem(
            "br-del",
            t("ctx.branch.delete"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteBranchConfirm {
                    name: b_del.clone(),
                    is_remote: false,
                    force: true,
                };
                cx.notify();
            }),
        ));
    }
}
