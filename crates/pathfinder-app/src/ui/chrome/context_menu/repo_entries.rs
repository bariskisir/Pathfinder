use super::{CtxEntry, citem, repo_extra};
use crate::state::{ActiveModal, PathFinderApp};
use std::path::PathBuf;

pub(super) fn build_repo_entries(
    app: &PathFinderApp,
    path: PathBuf,
    name: String,
    is_open: bool,
    favorite: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let p_open = path.clone();
    let p_fetch = path.clone();
    let p_pull = path.clone();
    let p_push = path.clone();
    let p_rem = path.clone();
    let p_cfg = path.clone();

    let mut out = vec![
        CtxEntry::Header(name),
        CtxEntry::Separator,
        citem(
            "repo-open",
            t("ctx.repo.open"),
            false,
            Box::new(move |a, _, cx| a.open_repo_bookmark(&p_open, cx)),
        ),
    ];
    if is_open {
        out.push(citem(
            "repo-refresh",
            t("menu.repo.refresh"),
            false,
            Box::new(|a, _, cx| a.refresh_active_repo(cx)),
        ));
    }
    out.extend([
        CtxEntry::Separator,
        citem(
            "repo-fetch",
            t("menu.remote.fetch_options"),
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_fetch, cx);
                let prune = a.settings.fetch_prune;
                let tags = a.settings.fetch_tags;
                a.open_modal_with_defaults(
                    ActiveModal::FetchOptions {
                        all_remotes: true,
                        prune,
                        tags,
                    },
                    ("Remote", "origin"),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "repo-pull",
            t("menu.remote.pull_options"),
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_pull, cx);
                let br = a
                    .active_tab()
                    .and_then(|tab| tab.status.branch.head_name.clone())
                    .unwrap_or_default();
                let mode = a.default_pull_mode();
                let autostash = a.settings.pull_autostash;
                let prune = a.settings.fetch_prune;
                a.open_modal_with_defaults(
                    ActiveModal::PullOptions {
                        mode,
                        autostash,
                        prune,
                    },
                    ("Remote", ""),
                    ("Branch", &br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "repo-push",
            t("menu.remote.push"),
            false,
            Box::new(move |a, _, cx| {
                a.switch_to_open_repo_or_open(&p_push, cx);
                a.request_push_default(cx);
            }),
        ),
        CtxEntry::Separator,
        citem(
            "repo-remotes",
            t("menu.remote.manage"),
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_rem, cx);
                a.open_manage_remotes_modal(w, cx);
            }),
        ),
        citem(
            "repo-settings",
            t("menu.repo.settings"),
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_cfg, cx);
                a.open_repo_settings_modal(w, cx);
            }),
        ),
        CtxEntry::Separator,
    ]);
    repo_extra::append_repo_tail_entries(&mut out, app, path, is_open, favorite);
    out
}
