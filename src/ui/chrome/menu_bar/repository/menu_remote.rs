use super::menu_remote_sub::{open_push_up_to_modal, submodule_submenu, subtree_submenu};
use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};

pub(super) fn build_remote_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();

    vec![
        item(
            "pull-dlg",
            t("menu.remote.pull_options"),
            format!("{mod_key}+P"),
            Box::new(PathFinderApp::open_pull_options),
        ),
        item(
            "fetch-cur",
            t("menu.remote.fetch_single"),
            "Alt+Shift+PgDn",
            Box::new(|a, _, cx| {
                let prune = a.settings.fetch_prune;
                let tags = a.settings.fetch_tags;
                let remote = a
                    .active_tab()
                    .and_then(|tab| {
                        tab.remotes
                            .iter()
                            .find(|r| r.name == "origin")
                            .or_else(|| tab.remotes.first())
                            .map(|r| r.name.clone())
                    })
                    .unwrap_or_else(|| "origin".to_string());
                a.fetch_with_options(Some(remote), false, prune, tags, cx);
            }),
        ),
        item(
            "fetch",
            t("menu.remote.fetch_all"),
            format!("{mod_key}+Shift+F"),
            Box::new(|a, _, cx| a.fetch_all(cx)),
        ),
        item(
            "fetch-dlg",
            t("menu.remote.fetch_options"),
            "",
            Box::new(|a, w, cx| {
                let (prune, tags) = (a.settings.fetch_prune, a.settings.fetch_tags);
                a.open_modal(ActiveModal::FetchOptions { all_remotes: true, prune, tags }, &["origin"], w, cx);
            }),
        ),
        item(
            "fetch-more",
            t("menu.remote.fetch_more"),
            "",
            Box::new(|a, w, cx| a.open_fetch_more_modal(None, w, cx)),
        ),
        MenuEntry::Separator,
        item("sync", t("menu.remote.sync"), format!("{mod_key}+Shift+U"), Box::new(|a, _, cx| a.request_sync(cx))),
        MenuEntry::Separator,
        item(
            "push",
            t("menu.remote.push"),
            format!("{mod_key}+U"),
            Box::new(|a, _, cx| a.request_push_default(cx)),
        ),
        item("push-to", t("menu.remote.push_to"), "Alt+Shift+PgUp", Box::new(PathFinderApp::open_push_to)),
        item("push-up-to", t("menu.remote.push_up_to"), "", Box::new(open_push_up_to_modal)),
        MenuEntry::Separator,
        item(
            "remote-add",
            t("menu.remote.add"),
            "",
            Box::new(crate::state::PathFinderApp::open_manage_remotes_modal),
        ),
        item(
            "remote-manage",
            t("menu.remote.manage"),
            "",
            Box::new(crate::state::PathFinderApp::open_manage_remotes_modal),
        ),
        MenuEntry::Separator,
        submodule_submenu(app),
        subtree_submenu(app),
        MenuEntry::Separator,
        item(
            "set-depth",
            t("menu.remote.set_depth"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal(ActiveModal::SetShallowDepth, &["origin", "50"], w, cx);
            }),
        ),
        item(
            "remote-props",
            t("menu.remote.properties"),
            "",
            Box::new(crate::state::PathFinderApp::open_manage_remotes_modal),
        ),
    ]
}
