use super::menu_branch_gitflow::git_flow_entries;
use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_git::{MergeMode, ResetMode};

pub(super) fn build_branch_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        item(
            "add-branch",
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
        item(
            "checkout-ref",
            t("menu.branch.checkout"),
            format!("{mod_key}+G"),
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
        item(
            "merge",
            t("menu.branch.merge"),
            format!("{mod_key}+M"),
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
        item(
            "rebase",
            t("menu.branch.rebase"),
            format!("{mod_key}+Shift+R"),
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RebaseBranch {
                        autostash: true,
                        rebase_merges: false,
                    },
                    ("Onto", "main"),
                    ("Upstream (optional)", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "irebase",
            t("menu.branch.irebase"),
            "",
            Box::new(|a, _, cx| {
                let base = a
                    .active_tab()
                    .and_then(|tab| {
                        let len = tab.journal.len();
                        let idx = len.saturating_sub(1).min(5);
                        tab.journal.get(idx).map(|r| r.commit.hash.clone())
                    })
                    .unwrap_or_else(|| "HEAD~3".to_string());
                a.open_interactive_rebase(base, cx);
            }),
        ),
        item(
            "reset",
            t("menu.branch.reset"),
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
        item(
            "add-tag",
            t("menu.branch.tag"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateTag {
                        target: None,
                        annotated: true,
                        gpg_sign: false,
                    },
                    ("Tag", "v0.1.0"),
                    ("Message", ""),
                    ("Target", "HEAD"),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "notes",
            t("menu.branch.notes"),
            "",
            Box::new(|a, w, cx| a.open_notes_manager(None, String::new(), w, cx)),
        ),
        MenuEntry::Separator,
    ];

    out.extend(git_flow_entries(app));

    out.extend([
        MenuEntry::Separator,
        item(
            "submodules",
            t("menu.branch.submodules"),
            "",
            Box::new(|a, w, cx| a.open_submodules_modal(w, cx)),
        ),
        item(
            "subtree",
            t("menu.branch.subtree"),
            "",
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::SubtreeManager { squash: true },
                    ("Prefix dir", "vendor/lib"),
                    ("Repository / remote", ""),
                    ("Branch / ref", "main"),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "worktrees",
            t("menu.branch.worktrees"),
            "",
            Box::new(|a, w, cx| a.open_worktrees_modal(w, cx)),
        ),
    ]);

    out
}
