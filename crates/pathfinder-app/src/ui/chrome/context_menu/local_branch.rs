use super::{CtxEntry, citem, remote_branch};
use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};
use pathfinder_git::MergeMode;

pub(super) fn build_local_branch_entries(
    app: &PathFinderApp,
    name: String,
    is_current: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (b_co, b_mg, b_rb, b_ff) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (b_new, b_ren, b_up) = (name.clone(), name.clone(), name.clone());
    let (b_unup, b_flt, b_cpy, b_rst) = (name.clone(), name.clone(), name.clone(), name.clone());

    let mut out = vec![CtxEntry::Header(name.clone()), CtxEntry::Separator];
    if !is_current {
        out.extend([
            citem(
                "br-co",
                t("ctx.branch.checkout"),
                false,
                Box::new(move |a, _, cx| a.checkout_ref(&b_co, cx)),
            ),
            citem(
                "br-mg",
                t("ctx.branch.merge_into_current"),
                false,
                Box::new(move |a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::MergeBranch {
                            mode: MergeMode::Default,
                            no_commit: false,
                        },
                        ("Branch", &b_mg),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            citem(
                "br-rb",
                t("ctx.branch.rebase_onto"),
                false,
                Box::new(move |a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::RebaseBranch {
                            autostash: true,
                            rebase_merges: false,
                        },
                        ("Onto", &b_rb),
                        ("Upstream", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            citem(
                "br-ff",
                t("menu.branch.ff_merge"),
                false,
                Box::new(move |a, _, cx| a.fast_forward_merge_ref(b_ff.clone(), cx)),
            ),
            CtxEntry::Separator,
        ]);
    }
    out.extend([
        citem(
            "br-rst",
            t("menu.local.reset"),
            true,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: b_rst.clone(),
                        mode: pathfinder_git::ResetMode::Mixed,
                    },
                    ("Ref", &b_rst),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-new",
            t("ctx.branch.create_from"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateBranch,
                    ("Branch", ""),
                    ("Start", &b_new),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-ren",
            t("ctx.branch.rename"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RenameBranch {
                        old_name: b_ren.clone(),
                    },
                    ("New Name", &b_ren),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-up",
            t("ctx.branch.set_upstream"),
            false,
            Box::new(move |a, w, cx| {
                a.set_upstream_picker_open = false;
                let def_up = a
                    .active_tab()
                    .and_then(|tab| {
                        tab.branches
                            .iter()
                            .find(|b| !b.is_remote && b.name == b_up)
                            .and_then(|b| b.upstream.clone())
                            .or_else(|| {
                                let candidate = format!("origin/{b_up}");
                                tab.branches
                                    .iter()
                                    .find(|b| b.is_remote && b.name == candidate)
                                    .map(|b| b.name.clone())
                            })
                            .or_else(|| {
                                tab.branches
                                    .iter()
                                    .find(|b| b.is_remote && !b.name.ends_with("/HEAD"))
                                    .map(|b| b.name.clone())
                            })
                    })
                    .unwrap_or_else(|| format!("origin/{b_up}"));
                a.open_modal_with_defaults(
                    ActiveModal::SetUpstream {
                        branch: b_up.clone(),
                    },
                    ("Upstream", &def_up),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "br-unset-up",
            t("ctx.branch.unset_upstream"),
            false,
            Box::new(move |a, _, cx| a.unset_upstream_branch(&b_unup, cx)),
        ),
        citem(
            "br-filter-log",
            t("ctx.branch.filter_log"),
            false,
            Box::new(move |a, _, cx| {
                a.set_perspective(pathfinder_core::Perspective::LogGraph, cx);
                a.set_log_ref_scope(LogRefScope::SelectedRef(b_flt.clone()), cx);
            }),
        ),
        citem(
            "br-copy-name",
            t("ctx.branch.copy_name"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(b_cpy.clone()));
                let msg = a.tf("toast.copied", &[("value", &b_cpy)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);
    remote_branch::append_local_branch_tail(&mut out, app, name, is_current);
    out
}
