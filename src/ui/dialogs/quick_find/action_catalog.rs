use super::action_catalog_branch::branch_query_help_commands;
use super::action_catalog_git::remote_local_commands;
use crate::foundation::{Perspective, platform};
use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use crate::ui::widgets::AppActionFn;

pub(crate) struct PaletteCommand {
    pub id: &'static str,
    pub category: &'static str,
    pub label: String,
    pub shortcut: String,
    pub run: AppActionFn,
}

pub(super) fn cmd(
    id: &'static str,
    category: &'static str,
    label: String,
    shortcut: impl Into<String>,
    run: AppActionFn,
) -> PaletteCommand {
    PaletteCommand { id, category, label, shortcut: shortcut.into(), run }
}

pub(super) fn all_palette_commands(app: &PathFinderApp) -> Vec<PaletteCommand> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let m = platform::primary_modifier_label();
    let mut out = vec![
        cmd(
            "open-repo",
            "Repository",
            t("menu.repo.open"),
            format!("{m}+O"),
            Box::new(|a, _, cx| a.open_repository_picker(cx)),
        ),
        cmd(
            "clone-repo",
            "Repository",
            t("menu.repo.clone"),
            format!("{m}+Shift+O"),
            Box::new(crate::state::PathFinderApp::open_clone_wizard),
        ),
        cmd(
            "scan-repos",
            "Repository",
            t("menu.repo.scan"),
            "",
            Box::new(crate::state::PathFinderApp::open_scan_repos_modal),
        ),
        cmd(
            "repo-settings",
            "Repository",
            t("menu.repo.settings"),
            format!("{m}+Alt+,"),
            Box::new(crate::state::PathFinderApp::open_repo_settings_modal),
        ),
        cmd(
            "user-config",
            "Repository",
            t("menu.repo.edit_config_user"),
            "",
            Box::new(|a, w, cx| a.open_user_git_config_modal(false, w, cx)),
        ),
        cmd(
            "worktrees",
            "Repository",
            t("menu.branch.worktrees"),
            "",
            Box::new(crate::state::PathFinderApp::open_worktrees_modal),
        ),
        cmd(
            "prune-wt",
            "Repository",
            t("menu.repo.prune_worktrees"),
            "",
            Box::new(crate::state::PathFinderApp::open_prune_worktrees),
        ),
        cmd(
            "hooks",
            "Repository",
            t("menu.repo.hooks"),
            "",
            Box::new(crate::state::PathFinderApp::open_hooks_manager),
        ),
        cmd(
            "sparse",
            "Repository",
            t("menu.repo.sparse"),
            "",
            Box::new(crate::state::PathFinderApp::open_sparse_checkout_manager),
        ),
        cmd(
            "select-committable",
            "Edit",
            t("menu.edit.select_committable"),
            "",
            Box::new(|a, _, cx| a.select_committable_files(cx)),
        ),
        cmd(
            "clear-output",
            "Edit",
            t("menu.edit.clear_output"),
            format!("{m}+Backspace"),
            Box::new(|a, _, cx| a.clear_output_log(cx)),
        ),
        cmd(
            "config-toolbar",
            "Edit",
            t("menu.edit.configure_toolbar"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::ConfigureToolbar;
                cx.notify();
            }),
        ),
        cmd(
            "preferences",
            "Edit",
            t("menu.edit.preferences"),
            format!("{m}+,"),
            Box::new(|a, w, cx| a.open_preferences_modal(PrefsTab::Appearance, w, cx)),
        ),
        cmd(
            "prev-change",
            "View",
            t("menu.view.prev_change"),
            "Shift+F6",
            Box::new(|a, _, cx| a.navigate_diff_change(-1, cx)),
        ),
        cmd(
            "next-change",
            "View",
            t("menu.view.next_change"),
            "F6",
            Box::new(|a, _, cx| a.navigate_diff_change(1, cx)),
        ),
        cmd("refresh", "View", t("menu.repo.refresh"), "F5", Box::new(|a, _, cx| a.refresh_active_repo(cx))),
        cmd(
            "toggle-toolbar",
            "View",
            t("menu.view.show_toolbar"),
            "",
            Box::new(|a, _, cx| a.toggle_show_toolbar(cx)),
        ),
        cmd(
            "toggle-output",
            "Window",
            t("menu.view.pane_output"),
            format!("{m}+`"),
            Box::new(|a, _, cx| a.toggle_output_pane(cx)),
        ),
        cmd(
            "persp-wt",
            "Window",
            t("menu.view.working_tree"),
            "Alt+1",
            Box::new(|a, _, cx| a.set_perspective(Perspective::WorkingTree, cx)),
        ),
        cmd(
            "persp-rev",
            "Window",
            t("menu.view.review"),
            "Alt+2",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Review, cx)),
        ),
        cmd(
            "persp-wf",
            "Window",
            t("menu.view.workflow"),
            "Alt+3",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Workflow, cx)),
        ),
        cmd(
            "persp-log",
            "Window",
            t("menu.view.log_graph"),
            "Alt+4",
            Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
        ),
        cmd(
            "persp-agents",
            "Window",
            t("perspective.agents"),
            "Alt+5",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Agents, cx)),
        ),
    ];
    out.extend(remote_local_commands(app, m));
    out.extend(branch_query_help_commands(app, m));
    out
}
