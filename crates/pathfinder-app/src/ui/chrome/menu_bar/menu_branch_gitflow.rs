use super::{MenuEntry, item, submenu};
use crate::state::{GitFlowActionKind, PathFinderApp};

pub(super) fn git_flow_submenu(app: &PathFinderApp) -> MenuEntry {
    let t = |k: &str| app.catalog.t(k).to_string();
    submenu(
        "sub-gitflow",
        t("menu.branch.git_flow"),
        vec![
            item(
                "gf-sf",
                t("menu.branch.gf_start_feat"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::StartFeature, w, cx);
                }),
            ),
            item(
                "gf-int",
                t("menu.branch.gf_integrate_dev"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::IntegrateDevelop, w, cx);
                }),
            ),
            item(
                "gf-ff",
                t("menu.branch.gf_finish_feat"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::FinishFeature, w, cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-sh",
                t("menu.branch.gf_start_hotfix"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::StartHotfix, w, cx);
                }),
            ),
            item(
                "gf-fh",
                t("menu.branch.gf_finish_hotfix"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::FinishHotfix, w, cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-sr",
                t("menu.branch.gf_start_rel"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::StartRelease, w, cx);
                }),
            ),
            item(
                "gf-fr",
                t("menu.branch.gf_finish_rel"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::FinishRelease, w, cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-ss",
                t("menu.branch.gf_start_support"),
                "",
                Box::new(|a, w, cx| {
                    a.open_git_flow_action_modal(GitFlowActionKind::StartSupport, w, cx);
                }),
            ),
            MenuEntry::Separator,
            item(
                "gf-cfg",
                t("menu.branch.gf_cfg"),
                "",
                Box::new(crate::state::PathFinderApp::open_git_flow_config_modal),
            ),
        ],
    )
}
