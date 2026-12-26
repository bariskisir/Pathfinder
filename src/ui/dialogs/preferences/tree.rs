use super::search::{label_matches, matched_option};
use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, point, prelude::FluentBuilder as _, px,
};

use super::tree_nodes::PREFS_TREE;

pub(super) fn prefs_page_title(tab: PrefsTab, cat: &Catalog) -> String {
    PREFS_TREE
        .iter()
        .find(|n| n.tab == tab)
        .map(|n| cat.t(n.label_key).to_string())
        .unwrap_or_else(|| cat.t("prefs.title").to_string())
}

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

    let search = app.prefs_search_input.read(cx).value().trim().to_lowercase().replace("i\u{307}", "i");
    let tree_scroll = app.prefs_tree_scroll_handle.clone();

    let mut list_items = div().w_full().flex().flex_col().gap(px(1.0));

    for node in PREFS_TREE {
        let label = cat.t(node.label_key).to_string();
        let matched = matched_option(node.tab, &search, cat);
        if !label_matches(&label, &search) && matched.is_none() {
            continue;
        }
        if search.is_empty() && node.parent_groups.iter().any(|g| app.prefs_collapsed_groups.contains(g)) {
            continue;
        }

        let on = node.tab == active_tab;
        let tab_kind = node.tab;
        let tab_id = format!("ptab-{tab_kind:?}");
        let tab_dbg = tab_id.clone();
        let indent = f32::from(node.depth) * 14.0;
        let is_collapsed = node.group_id.is_some_and(|g| app.prefs_collapsed_groups.contains(g));
        let editor_tab = matched.as_ref().and_then(|(_, editor_tab)| *editor_tab);

        let mut row = div()
            .id(SharedString::from(tab_id))
            .debug_selector(move || tab_dbg)
            .flex_shrink_0()
            .w_full()
            .when(matched.is_some(), |row| row.min_h(px(25.0)).py(px(3.0)))
            .when(matched.is_none(), |row| row.h(px(25.0)))
            .pl(px(6.0 + indent))
            .pr(px(6.0))
            .rounded(px(4.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on { accent } else { gpui_kit::transparent_black() })
            .text_color(if on { accent_fg } else { fg })
            .hover(move |s| if on { s.bg(accent) } else { s.bg(hover) })
            .on_click(cx.listener(move |this, _, w, cx| {
                this.prefs_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                if tab_kind == PrefsTab::GitConfig {
                    this.open_user_git_config_modal(true, w, cx);
                } else {
                    if let Some(editor_tab) = editor_tab {
                        this.prefs_editor_tab = editor_tab;
                    }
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
                        Icon::new(if is_collapsed { IconName::ChevronRight } else { IconName::ChevronDown })
                            .size(px(10.0))
                            .text_color(if on { accent_fg } else { muted }),
                    ),
            );
        } else {
            row = row.child(div().w(px(14.0)));
        }

        let mut labels = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .child(div().overflow_hidden().whitespace_nowrap().child(label));
        if let Some((option, _)) = matched {
            labels = labels.child(div().text_color(if on { accent_fg } else { muted }).child(option));
        }
        row = row.child(labels);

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
                .child(Scrollbar::vertical(&tree_scroll).id("prefs-tree-sb").viewport_from_layout()),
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
