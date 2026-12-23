use super::*;

pub(super) fn build_git_flow_entries(app: &PathFinderApp, has_repo: bool) -> Vec<ToolbarDropdownEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let (cfg_opt, head, local_branches) = app
        .active_tab()
        .map(|tab| {
            let locals: Vec<String> =
                tab.branches.iter().filter(|b| !b.is_remote).map(|b| b.name.clone()).collect();
            (tab.git_flow_cfg.clone(), tab.status.branch.head_name.clone().unwrap_or_default(), locals)
        })
        .unwrap_or_default();

    let configured = cfg_opt.is_some();
    let is_full = cfg_opt.as_ref().is_some_and(|c| c.mode == GitFlowMode::Full);
    let on_feature =
        cfg_opt.as_ref().is_some_and(|c| !c.feature_prefix.is_empty() && head.starts_with(&c.feature_prefix));
    let has_feature = cfg_opt.as_ref().is_some_and(|c| {
        !c.feature_prefix.is_empty() && local_branches.iter().any(|b| b.starts_with(&c.feature_prefix))
    });
    let has_hotfix = cfg_opt.as_ref().is_some_and(|c| {
        is_full && !c.hotfix_prefix.is_empty() && local_branches.iter().any(|b| b.starts_with(&c.hotfix_prefix))
    });
    let has_release = cfg_opt.as_ref().is_some_and(|c| {
        is_full && !c.release_prefix.is_empty() && local_branches.iter().any(|b| b.starts_with(&c.release_prefix))
    });

    vec![
        dd_item(
            "tbdd-gf-start-feat",
            t("menu.branch.gf_start_feat"),
            "",
            has_repo && configured,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::StartFeature, w, cx);
            }),
        ),
        dd_item(
            "tbdd-gf-int-dev",
            t("menu.branch.gf_integrate_dev"),
            "",
            has_repo && configured && on_feature,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::IntegrateDevelop, w, cx);
            }),
        ),
        dd_item(
            "tbdd-gf-finish-feat",
            t("menu.branch.gf_finish_feat"),
            "",
            has_repo && configured && (on_feature || has_feature),
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::FinishFeature, w, cx);
            }),
        ),
        ToolbarDropdownEntry::Separator,
        dd_item(
            "tbdd-gf-start-hotfix",
            t("menu.branch.gf_start_hotfix"),
            "",
            has_repo && is_full,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::StartHotfix, w, cx);
            }),
        ),
        dd_item(
            "tbdd-gf-finish-hotfix",
            t("menu.branch.gf_finish_hotfix"),
            "",
            has_repo && has_hotfix,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::FinishHotfix, w, cx);
            }),
        ),
        ToolbarDropdownEntry::Separator,
        dd_item(
            "tbdd-gf-start-rel",
            t("menu.branch.gf_start_rel"),
            "",
            has_repo && is_full,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::StartRelease, w, cx);
            }),
        ),
        dd_item(
            "tbdd-gf-finish-rel",
            t("menu.branch.gf_finish_rel"),
            "",
            has_repo && has_release,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::FinishRelease, w, cx);
            }),
        ),
        ToolbarDropdownEntry::Separator,
        dd_item(
            "tbdd-gf-start-support",
            t("menu.branch.gf_start_support"),
            "",
            has_repo && is_full,
            None,
            Box::new(|a, w, cx| {
                a.open_git_flow_action_modal(GitFlowActionKind::StartSupport, w, cx);
            }),
        ),
        ToolbarDropdownEntry::Separator,
        dd_item(
            "tbdd-gf-cfg",
            t("menu.branch.gf_cfg"),
            "",
            has_repo,
            None,
            Box::new(PathFinderApp::open_git_flow_config_modal),
        ),
    ]
}
