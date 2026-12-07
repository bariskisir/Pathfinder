use super::{MenuEntry, item, submenu};
use crate::state::{ActiveModal, GitFlowActionKind, PathFinderApp};

pub(super) fn git_flow_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-gitflow",
        t("menu.branch.git_flow"),
        vec![
            item(
                "gf-cfg",
                t("menu.branch.gf_cfg"),
                "",
                Box::new(crate::state::PathFinderApp::open_git_flow_config_modal),
            ),
            MenuEntry::Separator,
            item(
                "gf-sf",
                t("menu.branch.gf_start_feat"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::StartFeature),
                        ("Feature", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            item(
                "gf-ff",
                t("menu.branch.gf_finish_feat"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::FinishFeature),
                        ("Feature", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-sr",
                t("menu.branch.gf_start_rel"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::StartRelease),
                        ("Release", "1.0.0"),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            item(
                "gf-fr",
                t("menu.branch.gf_finish_rel"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::FinishRelease),
                        ("Release", "1.0.0"),
                        ("Tag", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-sh",
                t("menu.branch.gf_start_hotfix"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::StartHotfix),
                        ("Hotfix", "1.0.1"),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
            item(
                "gf-fh",
                t("menu.branch.gf_finish_hotfix"),
                "",
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowAction(GitFlowActionKind::FinishHotfix),
                        ("Hotfix", "1.0.1"),
                        ("Tag", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
            ),
        ],
    )
}
