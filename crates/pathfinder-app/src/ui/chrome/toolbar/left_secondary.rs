//! Secondary toolbar clusters: Stash (`Save Stash`, `Apply Stash`), Inspection
//! (`Log`, `Blame`, `Search`, `Conflicts`), and Branching (`Git-Flow`, `Branch`, `Merge`, `Rebase`, `Refresh`).

use super::buttons::ToolbarButtonSpec;
use super::buttons::ToolbarColors;
use super::buttons::cluster_gap;
use super::buttons::render_toolbar_btn;
use super::buttons::vsep;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::assets::IconName;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::Catalog;
use pathfinder_core::Perspective;
use pathfinder_core::ToolbarButtonsVisibility;
use pathfinder_core::ToolbarGroupsVisibility;
use pathfinder_git::MergeMode;

pub(super) struct SecondaryToolbarState {
    pub has_repo: bool,
    pub conflicts: usize,
    pub blame_active: bool,
    pub conflicts_active: bool,
    pub perspective: Perspective,
}

pub(super) fn render_secondary_groups(
    cat: &Catalog,
    c: &ToolbarColors,
    groups: &ToolbarGroupsVisibility,
    buttons: &ToolbarButtonsVisibility,
    state: SecondaryToolbarState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let has_repo = state.has_repo;
    let is_log_window = state.perspective == Perspective::LogGraph;
    let mut row = div().flex().items_center().gap(px(1.0));

    if groups.stash {
        let any_stash = buttons.save_stash || buttons.apply_stash;
        if buttons.save_stash {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "stash",
                    icon: IconName::Archive,
                    label: t("toolbar.stash"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::SaveStash {
                            include_untracked: true,
                            keep_index: false,
                            selected_only: false,
                        },
                        ("Stash message", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.apply_stash {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "apply-stash",
                    icon: IconName::ArchiveRestore,
                    label: t("toolbar.apply_stash"),
                    tint: c.warn_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, _, cx| a.apply_latest_stash(cx)),
                cx,
            ));
        }
        if any_stash {
            row = row.child(cluster_gap());
        }
    }

    if groups.inspect {
        let show_log = !is_log_window && buttons.log;
        let any_inspect = show_log || buttons.blame || buttons.investigate || buttons.conflicts;
        if show_log {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "log",
                    icon: IconName::GitGraph,
                    label: t("toolbar.log"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
                cx,
            ));
        }
        if buttons.blame {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "blame",
                    icon: IconName::Eye,
                    label: t("toolbar.blame"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: state.blame_active,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, _, cx| a.toggle_blame_view(cx)),
                cx,
            ));
        }
        if buttons.investigate {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "investigate",
                    icon: IconName::Search,
                    label: t("toolbar.grep"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(crate::state::PathFinderApp::open_grep_search),
                cx,
            ));
        }
        if buttons.conflicts {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "conflicts",
                    icon: IconName::GitMergeConflict,
                    label: if state.conflicts > 0 {
                        t("toolbar.resolve")
                    } else {
                        t("toolbar.conflicts")
                    },
                    tint: if state.conflicts > 0 {
                        c.conflict_fg
                    } else {
                        c.fg
                    },
                    enabled: has_repo,
                    active: state.conflicts_active,
                    has_dropdown: false,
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
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "git-flow",
                    icon: IconName::GitBranch,
                    label: t("menu.branch.git_flow"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::GitFlowConfig,
                        ("Main branch", "main"),
                        ("Develop branch", "develop"),
                        ("Feature prefix", "feature/"),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
            if any_branch_ops || buttons.refresh {
                row = row.child(vsep(c.border));
            }
        }
        if buttons.branch {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "branch",
                    icon: IconName::GitBranchPlus,
                    label: t("toolbar.branch"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::CreateBranch,
                        ("Branch name", ""),
                        ("Start point", "HEAD"),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.merge {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "merge",
                    icon: IconName::GitMerge,
                    label: t("toolbar.merge"),
                    tint: c.info_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::MergeBranch {
                            mode: MergeMode::Default,
                            no_commit: false,
                        },
                        ("Branch to merge", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.rebase {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "rebase",
                    icon: IconName::GitCompareArrows,
                    label: t("toolbar.rebase"),
                    tint: c.info_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::RebaseBranch {
                            autostash: true,
                            rebase_merges: false,
                        },
                        ("Target ref", "main"),
                        ("Upstream (optional)", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if any_branch_ops && buttons.refresh {
            row = row.child(vsep(c.border));
        }
        if buttons.refresh {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "refresh",
                    icon: IconName::RefreshCw,
                    label: t("toolbar.refresh"),
                    tint: c.fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, _, cx| a.refresh_active_repo(cx)),
                cx,
            ));
        }
    }

    row
}
