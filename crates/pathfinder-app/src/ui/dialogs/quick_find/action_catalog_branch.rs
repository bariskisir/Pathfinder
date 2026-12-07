use super::action_catalog::{PaletteCommand, cmd};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_git::MergeMode;

pub(super) fn branch_query_help_commands(app: &PathFinderApp, m: &str) -> Vec<PaletteCommand> {
    let t = |k: &str| app.catalog.t(k).to_string();
    vec![
        cmd(
            "add-branch",
            "Branch",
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
        cmd(
            "checkout",
            "Branch",
            t("menu.branch.checkout"),
            format!("{m}+G"),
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
        cmd(
            "merge",
            "Branch",
            t("menu.branch.merge"),
            format!("{m}+M"),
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
        cmd(
            "irebase",
            "Branch",
            t("menu.branch.irebase"),
            "",
            Box::new(|a, _, cx| {
                let b = a.default_interactive_rebase_base();
                a.open_interactive_rebase(b, cx);
            }),
        ),
        cmd(
            "git-flow",
            "Branch",
            t("menu.branch.gf_cfg"),
            "",
            Box::new(crate::state::PathFinderApp::open_git_flow_config_modal),
        ),
        cmd(
            "file-compare",
            "Query",
            t("menu.query.show_changes"),
            "F4",
            Box::new(|a, _, cx| a.open_file_compare(None, cx)),
        ),
        cmd(
            "file-history",
            "Query",
            t("menu.query.file_history"),
            format!("{m}+Shift+L"),
            Box::new(|a, _, cx| a.open_file_history(None, cx)),
        ),
        cmd(
            "blame",
            "Query",
            t("menu.query.blame"),
            format!("{m}+Shift+B"),
            Box::new(|a, _, cx| a.open_blame(None, None, cx)),
        ),
        cmd(
            "grep",
            "Query",
            t("menu.query.grep"),
            format!("{m}+Shift+G"),
            Box::new(crate::state::PathFinderApp::open_grep_search),
        ),
        cmd(
            "reflog",
            "Query",
            t("menu.query.reflog"),
            format!("{m}+Alt+R"),
            Box::new(|a, _, cx| a.open_reflog(cx)),
        ),
        cmd(
            "find-object",
            "Help",
            t("menu.help.find_object"),
            format!("{m}+Alt+P"),
            Box::new(crate::state::PathFinderApp::open_find_object),
        ),
        cmd(
            "diagnostics",
            "Help",
            t("menu.help.diagnostics"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::DiagnosticsDialog;
                cx.notify();
            }),
        ),
        cmd(
            "about",
            "Help",
            t("menu.help.about"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::AboutDialog;
                cx.notify();
            }),
        ),
    ]
}
