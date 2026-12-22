use super::{MenuEntry, item, item_if, submenu};
use crate::state::{ActiveModal, PathFinderApp, RepoSettingsTab};

pub(super) fn build_repository_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let recent_children: Vec<MenuEntry> = if app.settings.recent_repos.is_empty() {
        vec![item_if(
            "recent-empty",
            t("menu.repo.recent_empty"),
            "",
            false,
            Box::new(|_, _, _| {}),
        )]
    } else {
        app.settings
            .recent_repos
            .iter()
            .take(15)
            .enumerate()
            .map(|(idx, bm)| {
                let path = bm.path.clone();
                let label = format!("{} — {}", bm.name, bm.path.display());
                item(
                    format!("recent-{idx}"),
                    label,
                    "",
                    Box::new(move |a, _, cx| {
                        a.open_repo_bookmark(&path, cx);
                    }),
                )
            })
            .collect()
    };

    vec![
        item(
            "open",
            t("menu.repo.open"),
            format!("{mod_key}+O"),
            Box::new(|a, _, cx| a.open_repository_picker(cx)),
        ),
        submenu("recent-repos", t("menu.repo.recent"), recent_children),
        item(
            "init",
            t("menu.repo.init"),
            format!("{mod_key}+Shift+N"),
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::InitRepo,
                    ("Folder", ""),
                    ("Branch", "main"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "groups",
            t("menu.repo.groups"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RepoGroupsManager,
                    ("Group name", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "clone",
            t("menu.repo.clone"),
            format!("{mod_key}+Shift+O"),
            Box::new(crate::state::PathFinderApp::open_clone_wizard),
        ),
        item(
            "scan-repos",
            t("menu.repo.scan"),
            "",
            Box::new(crate::state::PathFinderApp::open_scan_repos_modal),
        ),
        item(
            "close-repo",
            t("menu.repo.close"),
            format!("{mod_key}+W"),
            Box::new(|a, _, cx| {
                let idx = a.active_tab_idx;
                a.close_tab(idx, cx);
            }),
        ),
        MenuEntry::Separator,
        item(
            "add-worktree",
            t("menu.repo.add_worktree"),
            "",
            Box::new(crate::state::PathFinderApp::open_worktrees_modal),
        ),
        item(
            "remove-worktree",
            t("menu.repo.remove_worktree"),
            "",
            Box::new(crate::state::PathFinderApp::open_worktrees_modal),
        ),
        item(
            "prune-worktrees",
            t("menu.repo.prune_worktrees"),
            "",
            Box::new(|a, _, cx| a.prune_obsolete_worktrees_async(cx)),
        ),
        MenuEntry::Separator,
        item(
            "repo-settings",
            t("menu.repo.settings"),
            format!("{mod_key}+Alt+,"),
            Box::new(crate::state::PathFinderApp::open_repo_settings_modal),
        ),
        submenu(
            "edit-git-config",
            t("menu.repo.edit_git_config"),
            vec![
                item(
                    "cfg-repo",
                    t("menu.repo.edit_config_repo"),
                    "",
                    Box::new(|a, w, cx| {
                        a.open_repo_settings_tab_modal(RepoSettingsTab::RawConfig, w, cx);
                    }),
                ),
                item(
                    "cfg-user",
                    t("menu.repo.edit_config_user"),
                    "",
                    Box::new(|a, w, cx| a.open_user_git_config_modal(false, w, cx)),
                ),
                MenuEntry::Separator,
                item(
                    "hooks",
                    t("menu.repo.hooks"),
                    "",
                    Box::new(crate::state::PathFinderApp::open_hooks_manager),
                ),
                item(
                    "sparse",
                    t("menu.repo.sparse"),
                    "",
                    Box::new(crate::state::PathFinderApp::open_sparse_checkout_manager),
                ),
            ],
        ),
        MenuEntry::Separator,
        item_if(
            "close-other-repos",
            t("menu.repo.close_others"),
            "",
            app.tabs.len() > 1,
            Box::new(|a, _, cx| {
                if let Some(root) = a.active_tab().map(|t| t.repo.root().to_path_buf()) {
                    a.close_other_tabs(&root, cx);
                }
            }),
        ),
        item(
            "quit",
            t("menu.repo.quit"),
            format!("{mod_key}+Q"),
            Box::new(|a, w, cx| a.quit_app(w, cx)),
        ),
    ]
}
