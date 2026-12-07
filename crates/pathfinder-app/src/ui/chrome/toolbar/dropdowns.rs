//! Anchored split-button dropdown menus for the main desktop toolbar:
//! `Pull ▾`, `Sync ▾`, `Push ▾`, `Save Stash ▾`, `Apply Stash ▾`, `Log ▾`, and `Git-Flow ▾`.

use crate::state::ActiveModal;
use crate::state::GitFlowActionKind;
use crate::state::PathFinderApp;
use crate::state::ToolbarDropdown;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::Anchor;
use gpui_kit::Context;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::MouseButton;
use gpui_kit::MouseDownEvent;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::anchored;
use gpui_kit::deferred;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;
use pathfinder_core::ShortcutRegistry;
use pathfinder_core::SyncOrder;
use pathfinder_core::current_platform;
use pathfinder_git::GitFlowMode;

pub(super) enum ToolbarDropdownEntry {
    Separator,
    Item {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        marker: Option<&'static str>,
        action: AppActionFn,
    },
}

fn dd_item(
    id: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
    enabled: bool,
    marker: Option<&'static str>,
    action: AppActionFn,
) -> ToolbarDropdownEntry {
    ToolbarDropdownEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: shortcut.into(),
        enabled,
        marker,
        action,
    }
}

fn shortcut_hint(id: &str) -> String {
    ShortcutRegistry::by_id(id)
        .map(|s| s.display_for_platform(current_platform()))
        .unwrap_or_default()
}

fn build_entries(app: &PathFinderApp, kind: ToolbarDropdown) -> Vec<ToolbarDropdownEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let has_repo = app.active_tab().is_some();

    match kind {
        ToolbarDropdown::Pull => vec![
            dd_item(
                "tbdd-fetch",
                t("toolbar.fetch"),
                shortcut_hint("remote.fetch"),
                has_repo,
                None,
                Box::new(|a, _, cx| {
                    let prune = a.settings.fetch_prune;
                    let tags = a.settings.fetch_tags;
                    a.fetch_with_options(None, prune, tags, false, cx);
                }),
            ),
            dd_item(
                "tbdd-fetch-all",
                t("menu.remote.fetch_all"),
                "",
                has_repo,
                None,
                Box::new(|a, _, cx| a.fetch_all(cx)),
            ),
            dd_item(
                "tbdd-fetch-more",
                t("menu.remote.fetch_more"),
                "",
                has_repo,
                None,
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
            ),
        ],

        ToolbarDropdown::Sync => {
            let order = app.settings.sync_order;
            vec![
                dd_item(
                    "tbdd-sync-push-pull",
                    t("toolbar.sync_push_then_pull"),
                    "",
                    has_repo,
                    (order == SyncOrder::PushThenPull).then_some("•"),
                    Box::new(|a, _, cx| {
                        a.settings.sync_order = SyncOrder::PushThenPull;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
                dd_item(
                    "tbdd-sync-pull-push",
                    t("toolbar.sync_pull_then_push"),
                    "",
                    has_repo,
                    (order == SyncOrder::PullThenPush).then_some("•"),
                    Box::new(|a, _, cx| {
                        a.settings.sync_order = SyncOrder::PullThenPush;
                        a.persist_settings();
                        cx.notify();
                    }),
                ),
            ]
        }

        ToolbarDropdown::Push => vec![dd_item(
            "tbdd-push-to",
            t("menu.remote.push_to"),
            shortcut_hint("remote.push_to"),
            has_repo,
            None,
            Box::new(|a, w, cx| {
                let remote = a
                    .active_tab()
                    .and_then(|tab| {
                        tab.remotes
                            .iter()
                            .find(|r| r.name == "origin")
                            .or_else(|| tab.remotes.first())
                            .map(|r| r.name.clone())
                    })
                    .unwrap_or_else(|| "origin".to_string());
                let branch = a
                    .active_tab()
                    .and_then(|tab| tab.status.branch.head_name.clone())
                    .unwrap_or_default();
                let tags = a.settings.push_all_tags;
                a.open_modal_with_defaults(
                    ActiveModal::PushTo {
                        force_with_lease: false,
                        force: false,
                        push_tags: tags,
                    },
                    ("Remote", &remote),
                    ("Target refspec", &branch),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        )],

        ToolbarDropdown::SaveStash => {
            let (has_sel, has_dirty) = app
                .active_tab()
                .map(|tab| {
                    let dirty = tab.status.entries.iter().any(|e| !e.is_unchanged());
                    (!tab.selected_files.is_empty(), dirty)
                })
                .unwrap_or((false, false));
            vec![
                dd_item(
                    "tbdd-stash-sel",
                    t("toolbar.stash_selection"),
                    "",
                    has_repo && has_sel,
                    None,
                    Box::new(|a, w, cx| {
                        a.open_modal_with_defaults(
                            ActiveModal::SaveStash {
                                include_untracked: true,
                                keep_index: false,
                                selected_only: true,
                            },
                            ("Stash message", ""),
                            ("", ""),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ),
                ToolbarDropdownEntry::Separator,
                dd_item(
                    "tbdd-quick-stash-all",
                    t("toolbar.quick_stash_all"),
                    "",
                    has_repo && has_dirty,
                    None,
                    Box::new(|a, _, cx| a.quick_stash_all(cx)),
                ),
                dd_item(
                    "tbdd-quick-stash-sel",
                    t("toolbar.quick_stash_selection"),
                    "",
                    has_repo && has_sel,
                    None,
                    Box::new(|a, _, cx| a.quick_stash_selection(cx)),
                ),
            ]
        }

        ToolbarDropdown::ApplyStash => {
            let stashes = app
                .active_tab()
                .map(|tab| tab.stashes.clone())
                .unwrap_or_default();
            if stashes.is_empty() {
                vec![dd_item(
                    "tbdd-stash-empty",
                    t("stashes.empty"),
                    "",
                    false,
                    None,
                    Box::new(|_, _, _| {}),
                )]
            } else {
                stashes
                    .iter()
                    .take(25)
                    .enumerate()
                    .map(|(i, s)| {
                        let sel = s.selector.clone();
                        let label = if s.branch_hint.is_empty() {
                            s.message.clone()
                        } else {
                            format!("On {}: {}", s.branch_hint, s.message)
                        };
                        dd_item(
                            format!("tbdd-apply-stash-{i}"),
                            label,
                            "",
                            true,
                            None,
                            Box::new(move |a, _, cx| a.apply_stash(&sel, cx)),
                        )
                    })
                    .collect()
            }
        }

        ToolbarDropdown::Log => {
            let selected_file = app
                .active_tab()
                .and_then(|tab| tab.selected_files.first().cloned());
            let has_sel = selected_file.is_some();
            vec![dd_item(
                "tbdd-log-selection",
                t("toolbar.log_selection"),
                "",
                has_repo && has_sel,
                None,
                Box::new(move |a, _, cx| {
                    a.open_file_history(selected_file.clone(), cx);
                }),
            )]
        }

        ToolbarDropdown::GitFlow => build_git_flow_entries(app, has_repo),
    }
}

fn build_git_flow_entries(app: &PathFinderApp, has_repo: bool) -> Vec<ToolbarDropdownEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let (cfg_opt, head, local_branches) = app
        .active_tab()
        .map(|tab| {
            let locals: Vec<String> = tab
                .branches
                .iter()
                .filter(|b| !b.is_remote)
                .map(|b| b.name.clone())
                .collect();
            (
                tab.git_flow_cfg.clone(),
                tab.status.branch.head_name.clone().unwrap_or_default(),
                locals,
            )
        })
        .unwrap_or_default();

    let configured = cfg_opt.is_some();
    let is_full = cfg_opt
        .as_ref()
        .is_some_and(|c| c.mode == GitFlowMode::Full);
    let on_feature = cfg_opt
        .as_ref()
        .is_some_and(|c| !c.feature_prefix.is_empty() && head.starts_with(&c.feature_prefix));
    let has_feature = cfg_opt.as_ref().is_some_and(|c| {
        !c.feature_prefix.is_empty()
            && local_branches
                .iter()
                .any(|b| b.starts_with(&c.feature_prefix))
    });
    let has_hotfix = cfg_opt.as_ref().is_some_and(|c| {
        is_full
            && !c.hotfix_prefix.is_empty()
            && local_branches
                .iter()
                .any(|b| b.starts_with(&c.hotfix_prefix))
    });
    let has_release = cfg_opt.as_ref().is_some_and(|c| {
        is_full
            && !c.release_prefix.is_empty()
            && local_branches
                .iter()
                .any(|b| b.starts_with(&c.release_prefix))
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

pub(super) fn render_toolbar_dropdown(
    app: &PathFinderApp,
    kind: ToolbarDropdown,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.menu_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.accent_blue);
    let sel_fg = color_to_hsla(p.accent_blue_fg);

    let entries = build_entries(app, kind);
    let min_w = match kind {
        ToolbarDropdown::ApplyStash => 280.0,
        ToolbarDropdown::Pull | ToolbarDropdown::Push => 240.0,
        ToolbarDropdown::GitFlow => 210.0,
        _ => 185.0,
    };

    let mut list = div()
        .id(SharedString::from(format!("tb-dd-{kind:?}")))
        .debug_selector(move || format!("tb-dd-{kind:?}"))
        .min_w(px(min_w))
        .max_w(px(420.0))
        .p(px(4.0))
        .rounded(px(5.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .flex()
        .flex_col()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_mouse_down_out(cx.listener(|this, _evt: &MouseDownEvent, _, cx| {
            this.set_open_toolbar_dropdown(None, cx);
        }));

    for entry in entries {
        match entry {
            ToolbarDropdownEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            ToolbarDropdownEntry::Item {
                id,
                label,
                shortcut,
                enabled,
                marker,
                action,
            } => {
                let id_dbg = id.clone();
                let mut row = div()
                    .id(SharedString::from(id))
                    .debug_selector(move || id_dbg)
                    .h(px(24.0))
                    .px(px(6.0))
                    .rounded(px(3.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .text_xs()
                    .text_color(if enabled { fg } else { muted })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .w(px(14.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(marker.unwrap_or("")),
                            )
                            .child(div().whitespace_nowrap().overflow_hidden().child(label)),
                    );
                if !shortcut.is_empty() {
                    row = row.child(
                        div()
                            .flex_shrink_0()
                            .text_color(muted)
                            .whitespace_nowrap()
                            .child(shortcut),
                    );
                }
                if enabled {
                    row = row
                        .cursor_pointer()
                        .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_toolbar_dropdown = None;
                            action(this, window, cx);
                        }));
                }
                list = list.child(row);
            }
        }
    }

    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(8.0))
            .child(div().mt(px(2.0)).child(list)),
    )
    .with_priority(15)
}
