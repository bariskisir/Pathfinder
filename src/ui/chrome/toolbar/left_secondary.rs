#[path = "stash.rs"]
mod stash;
use super::buttons::ToolbarButtonSpec;
use super::buttons::ToolbarColors;
use super::buttons::cluster_gap;
use super::buttons::render_toolbar_btn;
use super::buttons::vsep;
use crate::assets::AnyIcon;
use crate::assets::PathfinderIcon;
use crate::foundation::Catalog;
use crate::foundation::PathFinderPalette;
use crate::foundation::Perspective;
use crate::foundation::ToolbarButtonsVisibility;
use crate::foundation::ToolbarGroupsVisibility;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::state::ToolbarDropdown;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::assets::IconName;
use gpui_kit::div;
use gpui_kit::px;

pub(super) struct SecondaryToolbarState {
    pub has_repo: bool,
    pub conflicts: usize,
    pub blame_active: bool,
    pub conflicts_active: bool,
    pub perspective: Perspective,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_secondary_groups(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    c: &ToolbarColors,
    groups: &ToolbarGroupsVisibility,
    buttons: &ToolbarButtonsVisibility,
    state: SecondaryToolbarState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let has_repo = state.has_repo;
    let is_log_window = matches!(state.perspective, Perspective::LogGraph | Perspective::Agents);
    let mut row = div().flex_shrink_0().flex().items_center().gap(px(1.0));

    row = stash::buttons_row(row, app, p, c, has_repo, cx);
    if groups.inspect {
        let show_log = !is_log_window && buttons.log;
        let any_inspect = show_log || buttons.blame || buttons.investigate || buttons.conflicts;
        if show_log {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "log",
                    icon: AnyIcon::Pf(PathfinderIcon::Branch),
                    label: t("toolbar.log"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: Some(ToolbarDropdown::Log),
                    dropdown_only: false,
                },
                c,
                Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
                cx,
            ));
        }
        if buttons.blame {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "blame",
                    icon: AnyIcon::Kit(IconName::Eye),
                    label: t("toolbar.blame"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: state.blame_active,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, _, cx| a.toggle_blame_view(cx)),
                cx,
            ));
        }
        if buttons.investigate {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "investigate",
                    icon: AnyIcon::Pf(PathfinderIcon::Search),
                    label: t("toolbar.grep"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(crate::state::PathFinderApp::open_grep_search),
                cx,
            ));
        }
        if buttons.conflicts {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "conflicts",
                    icon: AnyIcon::Pf(PathfinderIcon::Warning),
                    label: if state.conflicts > 0 { t("toolbar.resolve") } else { t("toolbar.conflicts") },
                    tint: if state.conflicts > 0 { c.conflict_fg } else { c.fg },
                    enabled: has_repo,
                    active: state.conflicts_active,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, _, cx| a.toggle_conflict_solver_view(cx)),
                cx,
            ));
        }
        if any_inspect {
            row = row.child(cluster_gap());
        }
    }

    if groups.branch {
        let any_branch_ops = buttons.branch || buttons.merge || buttons.rebase;
        if buttons.git_flow {
            let gf_configured = app.active_tab().is_some_and(|tab| tab.git_flow_cfg.is_some());
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "git-flow",
                    icon: AnyIcon::Pf(PathfinderIcon::GitFork),
                    label: t("menu.branch.git_flow"),
                    tint: if gf_configured { c.added_fg } else { c.fg },
                    enabled: has_repo,
                    active: false,
                    dropdown: Some(ToolbarDropdown::GitFlow),
                    dropdown_only: true,
                },
                c,
                Box::new(PathFinderApp::open_git_flow_config_modal),
                cx,
            ));
            if any_branch_ops || buttons.refresh {
                row = row.child(vsep(c.border));
            }
        }
        if buttons.branch {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "branch",
                    icon: AnyIcon::Pf(PathfinderIcon::Branch),
                    label: t("toolbar.branch"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal(ActiveModal::CreateBranch, &["", "HEAD"], w, cx);
                }),
                cx,
            ));
        }
        if buttons.merge {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "merge",
                    icon: AnyIcon::Pf(PathfinderIcon::Merge),
                    label: t("toolbar.merge"),
                    tint: c.info_fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_integration(crate::state::Integration::Merge, "", w, cx);
                }),
                cx,
            ));
        }
        if buttons.rebase {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "rebase",
                    icon: AnyIcon::Pf(PathfinderIcon::Rebase),
                    label: t("toolbar.rebase"),
                    tint: c.info_fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_integration(crate::state::Integration::Rebase, "", w, cx);
                }),
                cx,
            ));
        }
        if any_branch_ops && buttons.refresh {
            row = row.child(vsep(c.border));
        }
        if buttons.refresh {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "refresh",
                    icon: AnyIcon::Kit(IconName::RefreshCw),
                    label: t("toolbar.refresh"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: None,
                    dropdown_only: false,
                },
                c,
                Box::new(|a, _, cx| a.refresh_active_repo(cx)),
                cx,
            ));
        }
    }

    row
}
