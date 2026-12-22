use super::local_branch::{build_branch_web_link, ctx_mod_key};
use super::{CtxEntry, citem_ext};
use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};
use pathfinder_git::{MergeMode, ResetMode};

pub(super) fn build_remote_branch_entries(app: &PathFinderApp, name: String) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let mk = ctx_mod_key();

    let (r_co, r_mg, r_rb, r_pto) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (r_log, r_rst, r_rsta, r_del) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (r_lnk, r_cpy) = (name.clone(), name);

    vec![
        citem_ext(
            "rbr-co",
            t("ctx.common.checkout"),
            format!("{mk}+G"),
            true,
            false,
            Box::new(move |a, _, cx| a.checkout_remote_branch(&r_co, cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "rbr-mg",
            t("ctx.common.merge"),
            format!("{mk}+M"),
            true,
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
        citem_ext(
            "rbr-rb",
            t("ctx.common.rebase"),
            format!("{mk}+D"),
            true,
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
        CtxEntry::Separator,
        citem_ext(
            "rbr-push",
            t("menu.remote.push"),
            "Alt+Page Up",
            false,
            false,
            Box::new(|_, _, _| {}),
        ),
        citem_ext(
            "rbr-push-to",
            t("ctx.remote.push_to"),
            "Alt+Shift+Page Up",
            true,
            false,
            Box::new(move |a, w, cx| {
                let (rem, br) = r_pto.split_once('/').unwrap_or(("origin", &r_pto));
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
        CtxEntry::Separator,
        citem_ext(
            "rbr-filter-log",
            t("ctx.common.log"),
            format!("{mk}+L"),
            true,
            false,
            Box::new(move |a, _, cx| {
                a.set_perspective(pathfinder_core::Perspective::LogGraph, cx);
                a.set_log_ref_scope(LogRefScope::SelectedRef(r_log.clone()), cx);
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "rbr-rst",
            t("menu.local.reset"),
            format!("{mk}+R"),
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: r_rst.clone(),
                        mode: ResetMode::Mixed,
                    },
                    ("Ref", &r_rst),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem_ext(
            "rbr-rst-adv",
            t("menu.local.reset_advanced"),
            format!("{mk}+Shift+R"),
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: r_rsta.clone(),
                        mode: ResetMode::Hard,
                    },
                    ("Ref", &r_rsta),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "rbr-del",
            t("menu.branch.delete"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteBranchConfirm {
                    name: r_del.clone(),
                    is_remote: true,
                    force: false,
                };
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "rbr-copy-link",
            t("ctx.branch.copy_link"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                let link = build_branch_web_link(a, &r_lnk, true);
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(link.clone()));
                let msg = a.tf("toast.copied", &[("value", &link)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem_ext(
            "rbr-copy-name",
            t("ctx.common.copy"),
            format!("{mk}+C"),
            true,
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(r_cpy.clone()));
                let msg = a.tf("toast.copied", &[("value", &r_cpy)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "rbr-tag-details",
            t("ctx.branch.show_tag_details"),
            "",
            false,
            false,
            Box::new(|_, _, _| {}),
        ),
    ]
}
