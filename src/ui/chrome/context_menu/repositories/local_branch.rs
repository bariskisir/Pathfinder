use super::{CtxEntry, citem_ext};
use crate::git::{HostingProvider, ResetMode, parse_remote_url};
use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};

pub(super) fn build_local_branch_entries(app: &PathFinderApp, name: String, is_current: bool) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let mk = ctx_mod_key();
    let has_upstream = app
        .active_tab()
        .is_some_and(|tab| tab.branches.iter().any(|b| !b.is_remote && b.name == name && b.upstream.is_some()));

    let (b_co, b_mg, b_rb, b_ff) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (b_push, b_pto, b_log, b_rst) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (b_rsta, b_ren, b_del, b_up) = (name.clone(), name.clone(), name.clone(), name.clone());
    let comparison = journal_comparison_entry(app, name.clone(), false, !is_current);
    let (b_unup, b_lnk, b_cpy) = (name.clone(), name.clone(), name);

    let mut entries = vec![
        citem_ext(
            "br-co",
            t("ctx.common.checkout"),
            format!("{mk}+G"),
            !is_current,
            false,
            Box::new(move |a, _, cx| a.checkout_ref(&b_co, cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-mg",
            t("ctx.common.merge"),
            format!("{mk}+M"),
            true,
            false,
            Box::new(move |a, w, cx| {
                let target = if is_current { "" } else { b_mg.as_str() };
                a.open_integration(crate::state::Integration::Merge, target, w, cx);
            }),
        ),
        citem_ext(
            "br-rb",
            t("ctx.common.rebase"),
            format!("{mk}+D"),
            true,
            false,
            Box::new(move |a, w, cx| {
                let target = if is_current { "" } else { b_rb.as_str() };
                a.open_integration(crate::state::Integration::Rebase, target, w, cx);
            }),
        ),
        citem_ext(
            "br-ff",
            t("menu.branch.ff_merge"),
            "",
            !is_current,
            false,
            Box::new(move |a, _, cx| a.fast_forward_merge_ref(b_ff.clone(), cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-push",
            t("menu.remote.push"),
            "Alt+Page Up",
            true,
            false,
            Box::new(move |a, _, cx| a.push_branch(b_push.clone(), cx)),
        ),
        citem_ext(
            "br-push-to",
            t("ctx.remote.push_to"),
            "Alt+Shift+Page Up",
            true,
            false,
            Box::new(move |a, w, cx| {
                let (rem, br) = resolve_local_branch_remote(a, &b_pto);
                a.open_modal(
                    ActiveModal::PushTo { force_with_lease: false, force: false, push_tags: false },
                    &[&rem, &br],
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-filter-log",
            t("ctx.common.log"),
            format!("{mk}+L"),
            true,
            false,
            Box::new(move |a, _, cx| {
                a.set_perspective(crate::foundation::Perspective::LogGraph, cx);
                a.set_log_ref_scope(LogRefScope::SelectedRef(b_log.clone()), cx);
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-rst",
            t("menu.local.reset"),
            format!("{mk}+R"),
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal(
                    ActiveModal::ResetToRef { target: b_rst.clone(), mode: ResetMode::Mixed },
                    &[&b_rst],
                    w,
                    cx,
                );
            }),
        ),
        citem_ext(
            "br-rst-adv",
            t("menu.local.reset_advanced"),
            format!("{mk}+Shift+R"),
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal(
                    ActiveModal::ResetToRef { target: b_rsta.clone(), mode: ResetMode::Hard },
                    &[&b_rsta],
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-ren",
            t("menu.branch.rename"),
            "F2",
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal(ActiveModal::RenameBranch { old_name: b_ren.clone() }, &[&b_ren], w, cx);
            }),
        ),
        citem_ext(
            "br-del",
            t("menu.branch.delete"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteBranchConfirm { name: b_del.clone(), is_remote: false, force: false };
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-up",
            t("menu.branch.set_tracked"),
            "",
            true,
            false,
            Box::new(move |a, w, cx| {
                a.set_upstream_picker_open = false;
                let (rem, br) = resolve_local_branch_remote(a, &b_up);
                let candidate = format!("{rem}/{br}");
                let def_up = a
                    .active_tab()
                    .and_then(|tab| {
                        tab.branches
                            .iter()
                            .find(|b| !b.is_remote && b.name == b_up)
                            .and_then(|b| b.upstream.clone())
                            .or_else(|| {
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
                    .unwrap_or(candidate);
                a.open_modal(ActiveModal::SetUpstream { branch: b_up.clone() }, &[&def_up], w, cx);
            }),
        ),
        citem_ext(
            "br-unset-up",
            t("ctx.branch.stop_tracking"),
            "",
            has_upstream,
            false,
            Box::new(move |a, _, cx| a.unset_upstream_branch(&b_unup, cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "br-copy-link",
            t("ctx.branch.copy_link"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                let link = build_branch_web_link(a, &b_lnk, false);
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(link.clone()));
                let msg = a.tf("toast.copied", &[("value", &link)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem_ext(
            "br-copy-name",
            t("ctx.common.copy"),
            format!("{mk}+C"),
            true,
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(b_cpy.clone()));
                let msg = a.tf("toast.copied", &[("value", &b_cpy)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        CtxEntry::Separator,
        citem_ext("br-tag-details", t("ctx.branch.show_tag_details"), "", false, false, Box::new(|_, _, _| {})),
    ];
    if let Some(item) = comparison {
        let section =
            entries.iter().position(|entry| matches!(entry, CtxEntry::Item { id, .. } if id == "br-filter-log"));
        if let Some(section) = section {
            entries.insert(section + 1, item);
        }
    }
    entries
}

pub(super) fn journal_comparison_entry(
    app: &PathFinderApp,
    name: String,
    remote: bool,
    enabled: bool,
) -> Option<CtxEntry> {
    (app.perspective == crate::foundation::Perspective::WorkingTree && app.settings.pane_visibility.journal).then(
        || {
            citem_ext(
                "branch-journal-comparison",
                app.t("journal.compare_in_journal").to_string(),
                "",
                enabled,
                false,
                Box::new(move |app, _, cx| app.show_journal_comparison(&name, remote, cx)),
            )
        },
    )
}

#[path = "branch_links.rs"]
mod branch_links;
pub(super) use branch_links::build_branch_web_link;
pub(super) use branch_links::ctx_mod_key;
pub(super) use branch_links::resolve_local_branch_remote;
