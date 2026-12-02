use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_git::PullMode;

pub(super) fn build_remote_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "fetch-dlg",
            t("menu.remote.fetch_options"),
            "",
            Box::new(|a, w, cx| {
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
        item(
            "fetch",
            t("menu.remote.fetch"),
            format!("{mod_key}+Shift+F"),
            Box::new(|a, _, cx| a.fetch_all(cx)),
        ),
        MenuEntry::Separator,
        item(
            "pull-dlg",
            t("menu.remote.pull_options"),
            format!("{mod_key}+P"),
            Box::new(|a, w, cx| {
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
        item(
            "pull-merge",
            t("menu.remote.pull_merge"),
            "",
            Box::new(|a, _, cx| a.pull_default(Some(PullMode::Merge), cx)),
        ),
        item(
            "pull-rebase",
            t("menu.remote.pull_rebase"),
            "",
            Box::new(|a, _, cx| a.pull_default(Some(PullMode::Rebase), cx)),
        ),
        item(
            "pull-ff",
            t("menu.remote.pull_ff"),
            "",
            Box::new(|a, _, cx| a.pull_default(Some(PullMode::FastForwardOnly), cx)),
        ),
        MenuEntry::Separator,
        item(
            "push",
            t("menu.remote.push"),
            format!("{mod_key}+U"),
            Box::new(|a, _, cx| a.push_default(cx)),
        ),
        item(
            "push-to",
            t("menu.remote.push_to"),
            "",
            Box::new(|a, w, cx| {
                let br = a
                    .active_tab()
                    .and_then(|tab| tab.status.branch.head_name.clone())
                    .unwrap_or_else(|| "main".into());
                a.open_modal_with_defaults(
                    ActiveModal::PushTo {
                        force_with_lease: false,
                        force: false,
                        push_tags: false,
                    },
                    ("Remote", "origin"),
                    ("Branch", &br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "sync",
            t("menu.remote.sync"),
            format!("{mod_key}+Shift+U"),
            Box::new(|a, _, cx| a.sync_repo(cx)),
        ),
        MenuEntry::Separator,
        item(
            "remotes",
            t("menu.remote.manage"),
            "",
            Box::new(|a, w, cx| a.open_manage_remotes_modal(w, cx)),
        ),
    ]
}
