use super::*;

pub(super) fn inspect(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_inspect: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.inspect;
    render_group_card(
        GroupCardSpec {
            id: "tbcfg-inspect",
            title: t("toolbar.group_inspect"),
            enabled: g.inspect,
            master_on: show,
            on_toggle_group: group_toggle(g_inspect),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-log",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("toolbar.log"),
                    b.log,
                    g_inspect,
                    |x| &mut x.log,
                ),
                btn_toggle(
                    "tbcfg-btn-blame",
                    AnyIcon::Kit(IconName::Eye),
                    t("toolbar.blame"),
                    b.blame,
                    g_inspect,
                    |x| &mut x.blame,
                ),
                btn_toggle(
                    "tbcfg-btn-investigate",
                    AnyIcon::Pf(PathfinderIcon::Search),
                    t("toolbar.grep"),
                    b.investigate,
                    g_inspect,
                    |x| &mut x.investigate,
                ),
                btn_toggle(
                    "tbcfg-btn-conflicts",
                    AnyIcon::Pf(PathfinderIcon::Warning),
                    t("toolbar.conflicts"),
                    b.conflicts,
                    g_inspect,
                    |x| &mut x.conflicts,
                ),
            ],
        },
        p,
        cx,
    )
}
pub(super) fn branch(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_branch: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.branch;
    render_group_card(
        GroupCardSpec {
            id: "tbcfg-branch",
            title: t("toolbar.group_branch"),
            enabled: g.branch,
            master_on: show,
            on_toggle_group: group_toggle(g_branch),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-git-flow",
                    AnyIcon::Pf(PathfinderIcon::GitFork),
                    t("menu.branch.git_flow"),
                    b.git_flow,
                    g_branch,
                    |x| &mut x.git_flow,
                ),
                btn_toggle(
                    "tbcfg-btn-branch",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("toolbar.branch"),
                    b.branch,
                    g_branch,
                    |x| &mut x.branch,
                ),
                btn_toggle(
                    "tbcfg-btn-merge",
                    AnyIcon::Pf(PathfinderIcon::Merge),
                    t("toolbar.merge"),
                    b.merge,
                    g_branch,
                    |x| &mut x.merge,
                ),
                btn_toggle(
                    "tbcfg-btn-rebase",
                    AnyIcon::Pf(PathfinderIcon::Rebase),
                    t("toolbar.rebase"),
                    b.rebase,
                    g_branch,
                    |x| &mut x.rebase,
                ),
                btn_toggle(
                    "tbcfg-btn-refresh",
                    AnyIcon::Kit(IconName::RefreshCw),
                    t("toolbar.refresh"),
                    b.refresh,
                    g_branch,
                    |x| &mut x.refresh,
                ),
            ],
        },
        p,
        cx,
    )
}
pub(super) fn persp(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_persp: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.perspectives;
    render_group_card(
        GroupCardSpec {
            id: "tbcfg-perspectives",
            title: t("toolbar.group_perspectives"),
            enabled: g.perspectives,
            master_on: show,
            on_toggle_group: group_toggle(g_persp),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-working-tree",
                    AnyIcon::Pf(PathfinderIcon::Folder),
                    t("perspective.working_tree"),
                    b.working_tree,
                    g_persp,
                    |x| &mut x.working_tree,
                ),
                btn_toggle(
                    "tbcfg-btn-review",
                    AnyIcon::Pf(PathfinderIcon::GitPullRequest),
                    t("perspective.review"),
                    b.review,
                    g_persp,
                    |x| &mut x.review,
                ),
                btn_toggle(
                    "tbcfg-btn-workflow",
                    AnyIcon::Pf(PathfinderIcon::GitFork),
                    t("perspective.workflow"),
                    b.workflow,
                    g_persp,
                    |x| &mut x.workflow,
                ),
                btn_toggle(
                    "tbcfg-btn-log-graph",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("perspective.log_graph"),
                    b.log_graph,
                    g_persp,
                    |x| &mut x.log_graph,
                ),
                btn_toggle(
                    "tbcfg-btn-agents",
                    AnyIcon::Pf(PathfinderIcon::Robot),
                    t("perspective.agents"),
                    b.agents,
                    g_persp,
                    |x| &mut x.agents,
                ),
            ],
        },
        p,
        cx,
    )
}
