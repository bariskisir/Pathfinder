//! Context menu entries for Branches tree section headers (`Local Branches`, `Tags`,
//! individual `Remote` nodes) and Log Graph / Commit Inspector file rows (`CommitFile`).

use super::{CtxEntry, citem, citem_ext, csubmenu};
use crate::state::{ActiveModal, BranchSectionKind, PathFinderApp, ToastKind};
use pathfinder_git::parse_remote_url;

fn remote_providers_submenu(t: &dyn Fn(&str) -> String, web_url: Option<String>) -> CtxEntry {
    let has_web = web_url.is_some();
    csubmenu(
        "rem-providers",
        t("ctx.remote.providers"),
        vec![
            citem_ext(
                "rem-prov-open",
                t("ctx.remote.open_browser"),
                "",
                has_web,
                false,
                Box::new(move |a, _, cx| {
                    if let Some(url) = &web_url
                        && let Err(e) = pathfinder_core::open_url(url)
                    {
                        a.notify_toast(ToastKind::Error, e.to_string(), cx);
                    }
                }),
            ),
            citem_ext(
                "rem-prov-prs",
                t("menu.review.pull_requests"),
                "",
                true,
                false,
                Box::new(|a, w, cx| a.open_review_board(false, w, cx)),
            ),
            citem_ext(
                "rem-prov-cfg",
                t("menu.review.configure"),
                "",
                true,
                false,
                Box::new(PathFinderApp::open_review_configure_modal),
            ),
            CtxEntry::Separator,
            citem_ext(
                "rem-prov-manage",
                t("menu.remote.manage"),
                "",
                true,
                false,
                Box::new(PathFinderApp::open_manage_remotes_modal),
            ),
        ],
    )
}

pub(super) fn build_branch_section_entries(
    app: &PathFinderApp,
    kind: BranchSectionKind,
    url: Option<String>,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    match kind {
        BranchSectionKind::Local => vec![
            citem_ext(
                "sec-add-branch",
                t("menu.branch.add"),
                "F7",
                true,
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
            ),
            CtxEntry::Separator,
            citem_ext(
                "sec-tag-details",
                t("ctx.branch.show_tag_details"),
                "",
                false,
                false,
                Box::new(|_, _, _| {}),
            ),
        ],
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
            let remote_url = app
                .active_tab()
                .and_then(|tab| tab.remotes.iter().find(|r| r.name == remote_name))
                .map(|r| r.fetch_url.clone())
                .or(url)
                .unwrap_or_default();
            let web_url = parse_remote_url(&remote_url).and_then(|p| p.web_url);

            let (r_push, r_pull, r_fetch, r_more) = (
                remote_name.clone(),
                remote_name.clone(),
                remote_name.clone(),
                remote_name.clone(),
            );
            let (r_ren, r_del, r_depth, r_props) = (
                remote_name.clone(),
                remote_name.clone(),
                remote_name.clone(),
                remote_name,
            );
            let url_copy = remote_url;
            let has_url = !url_copy.is_empty();

            vec![
                citem_ext(
                    "rem-push-to",
                    t("ctx.remote.push_to"),
                    "Alt+Shift+Page Up",
                    true,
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
                citem_ext(
                    "rem-pull",
                    t("menu.remote.pull_options"),
                    "Alt+Page Down",
                    true,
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
                citem_ext(
                    "rem-fetch",
                    t("menu.remote.fetch_single"),
                    "Alt+Shift+Page Down",
                    true,
                    false,
                    Box::new(move |a, _, cx| {
                        let prune = a.settings.fetch_prune;
                        let tags = a.settings.fetch_tags;
                        a.fetch_with_options(Some(r_fetch.clone()), false, prune, tags, cx);
                    }),
                ),
                citem_ext(
                    "rem-fetch-more",
                    t("menu.remote.fetch_more"),
                    "",
                    true,
                    false,
                    Box::new(move |a, w, cx| {
                        a.open_fetch_more_modal(Some(r_more.clone()), w, cx);
                    }),
                ),
                CtxEntry::Separator,
                citem_ext(
                    "rem-rename",
                    t("menu.branch.rename"),
                    "F2",
                    true,
                    false,
                    Box::new(move |a, w, cx| {
                        a.open_modal_with_defaults(
                            ActiveModal::RenameRemote {
                                old_name: r_ren.clone(),
                            },
                            ("Name", &r_ren),
                            ("", ""),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                CtxEntry::Separator,
                citem_ext(
                    "rem-remove",
                    t("menu.branch.delete"),
                    "",
                    true,
                    false,
                    Box::new(move |a, _, cx| {
                        let rn = r_del.clone();
                        let busy = a.tf("busy.removing_remote", &[("name", &rn)]);
                        let ok = a.tf("toast.removed_remote", &[("name", &rn)]);
                        a.run_async_git_op(busy, ok, move |repo| repo.remove_remote(&rn), cx);
                    }),
                ),
                CtxEntry::Separator,
                citem_ext(
                    "rem-copy-url",
                    t("menu.remote.copy_url"),
                    "",
                    has_url,
                    false,
                    Box::new(move |a, _, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                            url_copy.clone(),
                        ));
                        let msg = a.tf("toast.copied", &[("value", &url_copy)]);
                        a.notify_toast(ToastKind::Info, msg, cx);
                    }),
                ),
                CtxEntry::Separator,
                citem_ext(
                    "rem-set-depth",
                    t("menu.remote.set_depth"),
                    "",
                    true,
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
                CtxEntry::Separator,
                remote_providers_submenu(&t, web_url),
                CtxEntry::Separator,
                citem_ext(
                    "rem-props",
                    t("menu.remote.properties"),
                    "",
                    true,
                    false,
                    Box::new(move |a, w, cx| {
                        let (cur_fetch, cur_push) = a
                            .active_tab()
                            .and_then(|tab| tab.remotes.iter().find(|r| r.name == r_props))
                            .map(|r| {
                                let push = if r.push_url == r.fetch_url {
                                    String::new()
                                } else {
                                    r.push_url.clone()
                                };
                                (r.fetch_url.clone(), push)
                            })
                            .unwrap_or_default();
                        a.open_modal_with_defaults(
                            ActiveModal::ManageRemotes {
                                editing_remote: Some(r_props.clone()),
                                fetch_after_add: false,
                                test_status: None,
                            },
                            ("Remote", &r_props),
                            ("Fetch URL", &cur_fetch),
                            ("Push URL", &cur_push),
                            w,
                            cx,
                        );
                    }),
                ),
                citem_ext(
                    "rem-tag-details",
                    t("ctx.branch.show_tag_details"),
                    "",
                    false,
                    false,
                    Box::new(|_, _, _| {}),
                ),
            ]
        }
    }
}

pub(super) fn build_commit_file_entries(
    app: &PathFinderApp,
    commit_hash: String,
    path: String,
    file_idx: usize,
) -> Vec<CtxEntry> {
    super::file_entries::build_commit_file_entries(app, commit_hash, path, file_idx)
}
