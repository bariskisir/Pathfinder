//! Context menu entries for Branches tree section headers (`Local Branches`, `Tags`,
//! individual `Remote` nodes) and Log Graph / Commit Inspector file rows (`CommitFile`).

use super::CtxEntry;
use super::citem;
use crate::state::ActiveModal;
use crate::state::BranchSectionKind;
use crate::state::PathFinderApp;
use crate::state::ToastKind;

pub(super) fn build_branch_section_entries(
    app: &PathFinderApp,
    kind: BranchSectionKind,
    url: Option<String>,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    match kind {
        BranchSectionKind::Local => vec![citem(
            "sec-add-branch",
            t("menu.branch.add"),
            false,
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
        )],
        BranchSectionKind::Tags => vec![citem(
            "sec-add-tag",
            t("menu.branch.tag"),
            false,
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateTag {
                        target: None,
                        annotated: true,
                        gpg_sign: false,
                    },
                    ("Tag", ""),
                    ("Message", ""),
                    ("Target", "HEAD"),
                    w,
                    cx,
                );
            }),
        )],
        BranchSectionKind::Remote(remote_name) => {
            let r_push = remote_name.clone();
            let r_pull = remote_name.clone();
            let r_fetch = remote_name.clone();
            let r_more = remote_name.clone();
            let r_depth = remote_name.clone();
            let url_copy = url.unwrap_or_default();

            let mut out = vec![
                CtxEntry::Header(remote_name),
                CtxEntry::Separator,
                citem(
                    "rem-push-to",
                    t("menu.remote.push_to"),
                    false,
                    Box::new(move |a, w, cx| {
                        let br = a
                            .active_tab()
                            .and_then(|tab| tab.status.branch.head_name.clone())
                            .unwrap_or_default();
                        a.open_modal_with_defaults(
                            ActiveModal::PushTo {
                                force_with_lease: false,
                                force: false,
                                push_tags: false,
                            },
                            ("Remote", &r_push),
                            ("Branch", &br),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                CtxEntry::Separator,
                citem(
                    "rem-pull",
                    t("menu.remote.pull_options"),
                    false,
                    Box::new(move |a, w, cx| {
                        let mode = a.default_pull_mode();
                        let autostash = a.settings.pull_autostash;
                        let prune = a.settings.fetch_prune;
                        let br = a
                            .active_tab()
                            .and_then(|tab| tab.status.branch.head_name.clone())
                            .unwrap_or_default();
                        a.open_modal_with_defaults(
                            ActiveModal::PullOptions {
                                mode,
                                autostash,
                                prune,
                            },
                            ("Remote", &r_pull),
                            ("Branch", &br),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                citem(
                    "rem-fetch",
                    t("menu.remote.fetch_options"),
                    false,
                    Box::new(move |a, _, cx| {
                        let prune = a.settings.fetch_prune;
                        let tags = a.settings.fetch_tags;
                        a.fetch_with_options(Some(r_fetch.clone()), false, prune, tags, cx);
                    }),
                ),
                citem(
                    "rem-fetch-more",
                    t("menu.remote.fetch_more"),
                    false,
                    Box::new(move |a, w, cx| {
                        let prune = a.settings.fetch_prune;
                        let tags = a.settings.fetch_tags;
                        a.open_modal_with_defaults(
                            ActiveModal::FetchOptions {
                                all_remotes: false,
                                prune,
                                tags,
                            },
                            ("Remote", &r_more),
                            ("", ""),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                CtxEntry::Separator,
                citem(
                    "rem-manage",
                    t("menu.remote.manage"),
                    false,
                    Box::new(PathFinderApp::open_manage_remotes_modal),
                ),
            ];
            if !url_copy.is_empty() {
                out.push(citem(
                    "rem-copy-url",
                    t("menu.remote.copy_url"),
                    false,
                    Box::new(move |a, _, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                            url_copy.clone(),
                        ));
                        let msg = a.tf("toast.copied", &[("value", &url_copy)]);
                        a.notify_toast(ToastKind::Info, msg, cx);
                    }),
                ));
            }
            out.extend([
                CtxEntry::Separator,
                citem(
                    "rem-set-depth",
                    t("menu.remote.set_depth"),
                    false,
                    Box::new(move |a, w, cx| {
                        a.open_modal_with_defaults(
                            ActiveModal::SetShallowDepth,
                            ("Remote", &r_depth),
                            ("Depth", "50"),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                citem(
                    "rem-props",
                    t("menu.remote.properties"),
                    false,
                    Box::new(PathFinderApp::open_repo_settings_modal),
                ),
            ]);
            out
        }
    }
}

pub(super) fn build_commit_file_entries(
    app: &PathFinderApp,
    commit_hash: String,
    path: String,
    file_idx: usize,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (h_chg, p_chg) = (commit_hash.clone(), path.clone());
    let p_wt_cmp = path.clone();
    let p_open = path.clone();
    let p_exp = path.clone();
    let p_edit = path.clone();
    let p_log = path.clone();
    let (h_blm, p_blm) = (commit_hash.clone(), path.clone());
    let (h_cp, h_rv) = (commit_hash.clone(), commit_hash);
    let p_full = path.clone();
    let p_rel = path.clone();
    let p_name = path
        .rsplit_once('/')
        .map_or_else(|| path.clone(), |(_, name)| name.to_string());

    vec![
        citem(
            "cf-show-changes",
            t("menu.query.show_changes"),
            false,
            Box::new(move |a, _, cx| {
                a.open_commit_file_compare(h_chg.clone(), p_chg.clone(), file_idx, cx);
            }),
        ),
        citem(
            "cf-cmp-wt",
            t("menu.query.compare_wt"),
            false,
            Box::new(move |a, _, cx| {
                a.open_file_compare(Some(p_wt_cmp.clone()), cx);
            }),
        ),
        CtxEntry::Separator,
        citem(
            "cf-open",
            t("ctx.file.open_default"),
            false,
            Box::new(move |a, _, cx| a.open_repo_file_default(&p_open, cx)),
        ),
        citem(
            "cf-reveal",
            t("menu.repo.explorer"),
            false,
            Box::new(move |a, _, cx| a.reveal_repo_file_in_explorer(&p_exp, cx)),
        ),
        citem(
            "cf-edit",
            t("menu.local.edit_file"),
            false,
            Box::new(move |a, _, cx| a.open_repo_file_in_editor(&p_edit, cx)),
        ),
        CtxEntry::Separator,
        citem(
            "cf-log",
            t("menu.query.file_history"),
            false,
            Box::new(move |a, _, cx| a.open_file_history(Some(p_log.clone()), cx)),
        ),
        citem(
            "cf-blame",
            t("menu.query.blame"),
            false,
            Box::new(move |a, _, cx| a.open_blame(Some(p_blm.clone()), Some(h_blm.clone()), cx)),
        ),
        citem(
            "cf-grep",
            t("menu.query.grep"),
            false,
            Box::new(PathFinderApp::open_grep_search),
        ),
        CtxEntry::Separator,
        citem(
            "cf-cp",
            t("ctx.commit.cherry_pick"),
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::CherryPickOptions {
                    hash: h_cp.clone(),
                    subject: String::new(),
                    no_commit: false,
                    append_sha: false,
                };
                cx.notify();
            }),
        ),
        citem(
            "cf-rv",
            t("ctx.commit.revert"),
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::RevertOptions {
                    hash: h_rv.clone(),
                    subject: String::new(),
                    no_commit: false,
                };
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
        citem(
            "cf-copy-full",
            t("menu.edit.copy_full"),
            false,
            Box::new(move |a, _, cx| {
                if let Some(tab) = a.active_tab() {
                    let full = tab.repo.root().join(&p_full).to_string_lossy().into_owned();
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(full.clone()));
                    let msg = a.tf("toast.copied", &[("value", &full)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                }
            }),
        ),
        citem(
            "cf-copy-rel",
            t("menu.edit.copy_rel"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(p_rel.clone()));
                let msg = a.tf("toast.copied", &[("value", &p_rel)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem(
            "cf-copy-name",
            t("menu.edit.copy_name"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(p_name.clone()));
                let msg = a.tf("toast.copied", &[("value", &p_name)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]
}
