use super::*;

pub(super) fn labels(
    app: &PathFinderApp,
    kind: GitFlowActionKind,
    base_val: &str,
) -> (String, String, String, String, String, String) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let cfg = app.active_tab().and_then(|tab| tab.git_flow_cfg.clone()).unwrap_or_default();
    let head = app.active_tab().and_then(|tab| tab.status.branch.head_name.clone()).unwrap_or_default();
    match kind {
        GitFlowActionKind::StartFeature => (
            t("git_flow.title_start_feature"),
            t("git_flow.heading_start_feature"),
            cat.tf("git_flow.sub_fork_from", &[("base", base_val)]),
            t("git_flow.field_feature_name"),
            cfg.feature_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartHotfix => (
            t("git_flow.title_start_hotfix"),
            t("git_flow.heading_start_hotfix"),
            cat.tf("git_flow.sub_fork_from", &[("base", base_val)]),
            t("git_flow.field_hotfix_name"),
            cfg.hotfix_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartRelease => (
            t("git_flow.title_start_release"),
            t("git_flow.heading_start_release"),
            cat.tf("git_flow.sub_fork_from", &[("base", base_val)]),
            t("git_flow.field_release_name"),
            cfg.release_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartSupport => (
            t("git_flow.title_start_support"),
            t("git_flow.heading_start_support"),
            cat.tf("git_flow.sub_fork_from", &[("base", base_val)]),
            t("git_flow.field_support_name"),
            cfg.support_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::IntegrateDevelop => (
            t("menu.branch.gf_integrate_dev"),
            t("git_flow.heading_integrate_dev"),
            cat.tf("git_flow.sub_integrate_dev", &[("base", base_val), ("branch", &head)]),
            String::new(),
            String::new(),
            t("git_flow.btn_integrate"),
        ),
        GitFlowActionKind::FinishFeature => (
            t("menu.branch.gf_finish_feat"),
            t("menu.branch.gf_finish_feat"),
            cat.tf("git_flow.sub_finish_into", &[("base", base_val)]),
            t("git_flow.field_feature_name"),
            cfg.feature_prefix,
            t("git_flow.btn_finish"),
        ),
        GitFlowActionKind::FinishHotfix => (
            t("menu.branch.gf_finish_hotfix"),
            t("menu.branch.gf_finish_hotfix"),
            cat.tf("git_flow.sub_finish_into", &[("base", &cfg.master_branch)]),
            t("git_flow.field_hotfix_name"),
            cfg.hotfix_prefix,
            t("git_flow.btn_finish"),
        ),
        GitFlowActionKind::FinishRelease => (
            t("menu.branch.gf_finish_rel"),
            t("menu.branch.gf_finish_rel"),
            cat.tf("git_flow.sub_finish_into", &[("base", &cfg.master_branch)]),
            t("git_flow.field_release_name"),
            cfg.release_prefix,
            t("git_flow.btn_finish"),
        ),
    }
}
