use super::menu_branch_commit::{commit_rewrite_entries, open_selected_commit_modal};
use super::menu_branch_gitflow::git_flow_submenu;
use super::menu_branch_rebase_bisect::{bisect_submenu, rebase_submenu};
use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use pathfinder_git::MergeMode;

pub(super) fn build_branch_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        git_flow_submenu(app),
        item(
            "checkout-ref",
            t("menu.branch.checkout"),
            format!("{mod_key}+G"),
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CheckoutRef,
                    ("Ref", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        MenuEntry::Separator,
        item(
            "merge",
            t("menu.branch.merge"),
            format!("{mod_key}+M"),
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::MergeBranch {
                        mode: MergeMode::Default,
                        no_commit: false,
                    },
                    ("Branch", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "cherry-pick",
            t("menu.branch.cherry_pick"),
            format!("{mod_key}+Shift+M"),
            Box::new(|a, w, cx| open_selected_commit_modal(a, "cp", w, cx)),
        ),
        item(
            "revert-cmt",
            t("menu.branch.revert"),
            format!("{mod_key}+Alt+M"),
            Box::new(|a, w, cx| open_selected_commit_modal(a, "rev", w, cx)),
        ),
        rebase_submenu(app, mod_key),
        bisect_submenu(app),
        item(
            "ff-merge",
            t("menu.branch.ff_merge"),
            "",
            Box::new(|a, _, cx| a.fast_forward_merge_selected(cx)),
        ),
        item(
            "op-continue",
            t("menu.branch.continue"),
            "",
            Box::new(|a, _, cx| a.continue_in_progress_op(cx)),
        ),
        item(
            "op-abort",
            t("menu.branch.abort"),
            "",
            Box::new(|a, _, cx| a.request_abort_in_progress_op(cx)),
        ),
        MenuEntry::Separator,
        item(
            "add-branch",
            t("menu.branch.add"),
            "F7",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateBranch,
                    ("Branch", ""),
                    ("Start", "HEAD"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "add-tag",
            t("menu.branch.tag"),
            "Shift+F7",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateTag {
                        target: None,
                        annotated: true,
                        gpg_sign: false,
                    },
                    ("Tag", "v0.1.0"),
                    ("Message", ""),
                    ("Target", "HEAD"),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "rename-branch",
            t("menu.branch.rename"),
            "F2",
            Box::new(|a, w, cx| {
                let Some(br) = a.active_tab().and_then(|t| {
                    t.selected_branch
                        .clone()
                        .or_else(|| t.status.branch.head_name.clone())
                }) else {
                    let msg = a.t("toast.select_branch_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                    return;
                };
                a.open_modal_with_defaults(
                    ActiveModal::RenameBranch {
                        old_name: br.clone(),
                    },
                    ("New name", &br),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "delete-branch",
            t("menu.branch.delete"),
            "",
            Box::new(|a, _, cx| {
                let Some(br) = a.active_tab().and_then(|t| t.selected_branch.clone()) else {
                    let msg = a.t("toast.select_branch_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                    return;
                };
                let is_remote = br.contains('/')
                    && a.active_tab()
                        .is_some_and(|t| t.branches.iter().any(|b| b.name == br && b.is_remote));
                a.modal = ActiveModal::DeleteBranchConfirm {
                    name: br,
                    is_remote,
                    force: !is_remote,
                };
                cx.notify();
            }),
        ),
        MenuEntry::Separator,
    ];
    out.extend(commit_rewrite_entries(app, mod_key));
    out
}
