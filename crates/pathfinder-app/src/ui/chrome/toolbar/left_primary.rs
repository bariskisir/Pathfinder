//! Primary left-hand toolbar clusters: Remote sync (`Pull`, `Fetch`, `Sync`, `Push`),
//! `Commit`, and Working Tree staging (`Stage`, `Index Editor`, `Unstage`, `Discard`).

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

pub(super) struct PrimaryToolbarState {
    pub has_repo: bool,
    pub index_editor_active: bool,
    pub perspective: Perspective,
}

pub(super) fn render_primary_groups(
    cat: &Catalog,
    c: &ToolbarColors,
    groups: &ToolbarGroupsVisibility,
    buttons: &ToolbarButtonsVisibility,
    state: PrimaryToolbarState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let has_repo = state.has_repo;
    let is_log_window = state.perspective == Perspective::LogGraph;
    let mut row = div().flex().items_center().gap(px(1.0));
    let mut has_prev = false;

    if groups.sync {
        let any_sync = buttons.pull || buttons.fetch || buttons.sync || buttons.push;
        if buttons.pull {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "pull",
                    icon: IconName::ArrowDown,
                    label: t("toolbar.pull"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, w, cx| {
                    let (rem, br) = a
                        .active_tab()
                        .map(|tab| {
                            if tab.status.branch.upstream.is_some() {
                                (String::new(), String::new())
                            } else {
                                let r = tab
                                    .remotes
                                    .iter()
                                    .find(|r| r.name == "origin")
                                    .or_else(|| tab.remotes.first())
                                    .map(|r| r.name.clone())
                                    .unwrap_or_default();
                                let b = tab.status.branch.head_name.clone().unwrap_or_default();
                                (r, b)
                            }
                        })
                        .unwrap_or_default();
                    let mode = a.default_pull_mode();
                    let autostash = a.settings.pull_autostash;
                    let prune = a.settings.fetch_prune;
                    a.open_modal_with_defaults(
                        ActiveModal::PullOptions {
                            mode,
                            autostash,
                            prune,
                        },
                        ("Remote", &rem),
                        ("Branch", &br),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.fetch {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "fetch",
                    icon: IconName::Download,
                    label: t("toolbar.fetch"),
                    tint: c.info_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, w, cx| {
                    let prune = a.settings.fetch_prune;
                    let tags = a.settings.fetch_tags;
                    a.open_modal_with_defaults(
                        ActiveModal::FetchOptions {
                            all_remotes: true,
                            prune,
                            tags,
                        },
                        ("Remote", "origin"),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.sync {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "sync",
                    icon: IconName::ArrowUpDown,
                    label: t("toolbar.sync"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, _, cx| a.sync_repo(cx)),
                cx,
            ));
        }
        if buttons.push {
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "push",
                    icon: IconName::ArrowUp,
                    label: t("toolbar.push"),
                    tint: c.warn_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: true,
                },
                c,
                Box::new(|a, _, cx| a.push_default(cx)),
                cx,
            ));
        }
        has_prev = any_sync;
    }

    if groups.commit {
        let show_commit = !is_log_window && buttons.commit;
        let any_staging = buttons.stage || buttons.index_editor || buttons.unstage;
        let show_discard = buttons.discard;
        let any_commit_cluster = show_commit || any_staging || show_discard;

        if show_commit {
            if has_prev {
                row = row.child(vsep(c.border));
            }
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "commit",
                    icon: IconName::Check,
                    label: t("commit.button"),
                    tint: c.added_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, _, cx| a.open_commit_dialog(cx)),
                cx,
            ));
            has_prev = true;
        }

        if any_staging {
            if show_commit {
                row = row.child(cluster_gap());
            } else if has_prev {
                row = row.child(vsep(c.border));
            }
            if buttons.stage {
                row = row.child(render_toolbar_btn(
                    ToolbarButtonSpec {
                        id: "stage",
                        icon: IconName::Plus,
                        label: t("toolbar.stage"),
                        tint: c.added_fg,
                        enabled: has_repo,
                        active: false,
                        has_dropdown: false,
                    },
                    c,
                    Box::new(|a, _, cx| a.stage_selected_files(cx)),
                    cx,
                ));
            }
            if buttons.index_editor {
                row = row.child(render_toolbar_btn(
                    ToolbarButtonSpec {
                        id: "index-editor",
                        icon: IconName::FilePen,
                        label: t("toolbar.index_editor"),
                        tint: c.fg,
                        enabled: has_repo,
                        active: state.index_editor_active,
                        has_dropdown: false,
                    },
                    c,
                    Box::new(crate::state::PathFinderApp::toggle_index_editor_view),
                    cx,
                ));
            }
            if buttons.unstage {
                row = row.child(render_toolbar_btn(
                    ToolbarButtonSpec {
                        id: "unstage",
                        icon: IconName::Minus,
                        label: t("toolbar.unstage"),
                        tint: c.fg,
                        enabled: has_repo,
                        active: false,
                        has_dropdown: false,
                    },
                    c,
                    Box::new(|a, _, cx| a.unstage_selected_files(cx)),
                    cx,
                ));
            }
            has_prev = true;
        }

        if show_discard {
            if has_prev {
                row = row.child(vsep(c.border));
            }
            row = row.child(render_toolbar_btn(
                ToolbarButtonSpec {
                    id: "discard",
                    icon: IconName::RotateCcw,
                    label: t("toolbar.discard"),
                    tint: c.conflict_fg,
                    enabled: has_repo,
                    active: false,
                    has_dropdown: false,
                },
                c,
                Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
                cx,
            ));
        }

        if any_commit_cluster {
            row = row.child(vsep(c.border));
        }
    } else if has_prev {
        row = row.child(vsep(c.border));
    }

    row
}
