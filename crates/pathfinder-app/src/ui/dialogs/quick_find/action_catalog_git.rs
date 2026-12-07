use super::action_catalog::{PaletteCommand, cmd};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_git::ResetMode;

pub(super) fn remote_local_commands(app: &PathFinderApp, m: &str) -> Vec<PaletteCommand> {
    let t = |k: &str| app.catalog.t(k).to_string();
    vec![
        cmd(
            "fetch-all",
            "Remote",
            t("menu.remote.fetch_all"),
            format!("{m}+Shift+F"),
            Box::new(|a, _, cx| a.fetch_all(cx)),
        ),
        cmd(
            "pull",
            "Remote",
            t("menu.remote.pull_options"),
            format!("{m}+P"),
            Box::new(|a, _, cx| a.pull_default(None, cx)),
        ),
        cmd(
            "push",
            "Remote",
            t("menu.remote.push"),
            format!("{m}+U"),
            Box::new(|a, _, cx| a.request_push_default(cx)),
        ),
        cmd(
            "sync",
            "Remote",
            t("menu.remote.sync"),
            format!("{m}+Shift+U"),
            Box::new(|a, _, cx| a.sync_repo(cx)),
        ),
        cmd(
            "remotes",
            "Remote",
            t("menu.remote.manage"),
            "",
            Box::new(crate::state::PathFinderApp::open_manage_remotes_modal),
        ),
        cmd(
            "submodules",
            "Remote",
            t("menu.branch.submodules"),
            "",
            Box::new(crate::state::PathFinderApp::open_submodules_modal),
        ),
        cmd(
            "set-depth",
            "Remote",
            t("menu.remote.set_depth"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::SetShallowDepth,
                    ("Remote", "origin"),
                    ("Depth", "50"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        cmd(
            "commit",
            "Local",
            t("menu.local.commit"),
            format!("{m}+K"),
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ),
        cmd(
            "stage-all",
            "Local",
            t("menu.local.stage_all"),
            format!("{m}+Shift+A"),
            Box::new(|a, _, cx| a.stage_all(cx)),
        ),
        cmd(
            "unstage-all",
            "Local",
            t("menu.local.unstage_all"),
            format!("{m}+Alt+A"),
            Box::new(|a, _, cx| a.unstage_all(cx)),
        ),
        cmd(
            "index-editor",
            "Local",
            t("menu.local.index_editor"),
            format!("{m}+Shift+I"),
            Box::new(crate::state::PathFinderApp::open_index_editor),
        ),
        cmd(
            "fix-eol",
            "Local",
            t("menu.local.fix_eol"),
            "",
            Box::new(|a, _, cx| a.fix_line_endings_selected(cx)),
        ),
        cmd(
            "fix-case",
            "Local",
            t("menu.local.fix_case"),
            "",
            Box::new(crate::state::PathFinderApp::open_fix_case_change_modal),
        ),
        cmd(
            "conflict-solver",
            "Local",
            t("menu.local.conflict_solver"),
            format!("{m}+Alt+C"),
            Box::new(|a, _, cx| a.open_conflict_solver(None, cx)),
        ),
        cmd(
            "reset",
            "Local",
            t("menu.local.reset"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: "HEAD".into(),
                        mode: ResetMode::Mixed,
                    },
                    ("Ref", "HEAD"),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        cmd(
            "undo-commit",
            "Local",
            t("menu.local.undo_commit"),
            "",
            Box::new(|a, _, cx| a.request_undo_last_commit(cx)),
        ),
        cmd(
            "clean",
            "Local",
            t("menu.local.clean"),
            "",
            Box::new(|a, _, cx| a.open_clean_dialog(true, false, cx)),
        ),
        cmd(
            "lfs",
            "Local",
            t("menu.local.lfs"),
            "",
            Box::new(crate::state::PathFinderApp::open_lfs_manager),
        ),
    ]
}
