use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, point, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

struct TreeNode {
    tab: PrefsTab,
    label_key: &'static str,
    depth: u8,
    group_id: Option<&'static str>,
    parent_groups: &'static [&'static str],
}

const PREFS_TREE: &[TreeNode] = &[
    TreeNode {
        tab: PrefsTab::Workspace,
        label_key: "prefs.tree_main_window",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Git,
        label_key: "prefs.tree_commands",
        depth: 0,
        group_id: Some("commands"),
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::StandardWindow,
        label_key: "prefs.tree_standard_window",
        depth: 1,
        group_id: None,
        parent_groups: &["commands"],
    },
    TreeNode {
        tab: PrefsTab::LogWorkingTree,
        label_key: "prefs.tree_log_wt",
        depth: 1,
        group_id: Some("log_wt"),
        parent_groups: &["commands"],
    },
    TreeNode {
        tab: PrefsTab::LogOptions,
        label_key: "prefs.tree_log",
        depth: 2,
        group_id: None,
        parent_groups: &["commands", "log_wt"],
    },
    TreeNode {
        tab: PrefsTab::BackgroundCommands,
        label_key: "prefs.tree_bg_commands",
        depth: 1,
        group_id: None,
        parent_groups: &["commands"],
    },
    TreeNode {
        tab: PrefsTab::GitExecutable,
        label_key: "prefs.tree_git_executable",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::GitConfig,
        label_key: "prefs.tree_git_config",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Authentication,
        label_key: "prefs.tree_authentication",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Appearance,
        label_key: "prefs.tree_user_interface",
        depth: 0,
        group_id: Some("ui"),
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Diff,
        label_key: "prefs.tree_text_editors",
        depth: 1,
        group_id: None,
        parent_groups: &["ui"],
    },
    TreeNode {
        tab: PrefsTab::Shortcuts,
        label_key: "prefs.tree_shortcuts",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::ExternalTools,
        label_key: "prefs.tree_tools",
        depth: 0,
        group_id: Some("tools"),
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::DiffTools,
        label_key: "prefs.tree_diff_tools",
        depth: 1,
        group_id: None,
        parent_groups: &["tools"],
    },
    TreeNode {
        tab: PrefsTab::ConflictSolvers,
        label_key: "prefs.tree_conflict_solvers",
        depth: 1,
        group_id: None,
        parent_groups: &["tools"],
    },
    TreeNode {
        tab: PrefsTab::Proxy,
        label_key: "prefs.tree_proxy",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Telemetry,
        label_key: "prefs.tree_telemetry",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::Updates,
        label_key: "prefs.tree_updates",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
    TreeNode {
        tab: PrefsTab::LowLevel,
        label_key: "prefs.tree_low_level",
        depth: 0,
        group_id: None,
        parent_groups: &[],
    },
];

pub(super) fn prefs_page_title(tab: PrefsTab, cat: &Catalog) -> String {
    PREFS_TREE
        .iter()
        .find(|n| n.tab == tab)
        .map(|n| cat.t(n.label_key).to_string())
        .unwrap_or_else(|| cat.t("prefs.title").to_string())
}

/// Renders the searchable collapsible Preferences sidebar tree with a dedicated
/// vertical scrollbar lane so the scrollbar thumb never overlaps tree labels.
pub(super) fn render_prefs_tree(
    app: &PathFinderApp,
    active_tab: PrefsTab,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let search = app
        .prefs_search_input
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let tree_scroll = app.prefs_tree_scroll_handle.clone();

    let mut list_items = div().w_full().flex().flex_col().gap(px(1.0));

    for node in PREFS_TREE {
        let label = cat.t(node.label_key).to_string();
        if !search.is_empty() && !label.to_lowercase().contains(&search) {
            continue;
        }
        if search.is_empty()
            && node
                .parent_groups
                .iter()
                .any(|g| app.prefs_collapsed_groups.contains(g))
        {
            continue;
        }

        let on = node.tab == active_tab;
        let tab_kind = node.tab;
        let tab_id = format!("ptab-{tab_kind:?}");
        let tab_dbg = tab_id.clone();
        let indent = f32::from(node.depth) * 14.0;
        let is_collapsed = node
            .group_id
            .is_some_and(|g| app.prefs_collapsed_groups.contains(g));

        let mut row = div()
            .id(SharedString::from(tab_id))
            .debug_selector(move || tab_dbg)
            .w_full()
            .h(px(25.0))
            .pl(px(6.0 + indent))
            .pr(px(6.0))
            .rounded(px(4.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if on { accent_fg } else { fg })
            .hover(move |s| if on { s.bg(accent) } else { s.bg(hover) })
            .on_click(cx.listener(move |this, _, w, cx| {
                this.prefs_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                if tab_kind == PrefsTab::GitConfig {
                    this.open_user_git_config_modal(true, w, cx);
                } else {
                    this.modal = ActiveModal::Preferences(tab_kind);
                    cx.notify();
                }
            }));

        if let Some(gid) = node.group_id {
            row = row.child(
                div()
                    .id(SharedString::from(format!("ptree-exp-{gid}")))
                    .w(px(14.0))
                    .h(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if !this.prefs_collapsed_groups.remove(gid) {
                            this.prefs_collapsed_groups.insert(gid);
                        }
                        cx.notify();
                    }))
                    .child(
                        Icon::new(if is_collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(10.0))
                        .text_color(if on { accent_fg } else { muted }),
                    ),
            );
        } else {
            row = row.child(div().w(px(14.0)));
        }

        row = row.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(label),
        );

        list_items = list_items.child(row);
    }

    let list_with_lane = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .flex()
        .flex_row()
        .gap(px(4.0))
        .child(
            div()
                .id("prefs-tree-scroll")
                .debug_selector(|| "prefs-tree-panel".to_string())
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_y_scroll()
                .track_scroll(&tree_scroll)
                .child(list_items),
        )
        .child(
            div()
                .id("prefs-tree-scrollbar-lane")
                .debug_selector(|| "prefs-tree-scrollbar-lane".to_string())
                .w(px(14.0))
                .h_full()
                .flex_shrink_0()
                .relative()
                .child(
                    Scrollbar::vertical(&tree_scroll)
                        .id("prefs-tree-sb")
                        .viewport_from_layout(),
                ),
        );

    div()
        .w(px(244.0))
        .h_full()
        .pr(px(8.0))
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(Input::new(&app.prefs_search_input).small())
        .child(list_with_lane)
}
