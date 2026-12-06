use crate::state::{BranchesTab, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, ScrollStrategy,
    StatefulInteractiveElement, Styled, div, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};

/// Renders the horizontal 3-tab strip (`Local` | `Remote` | `Tags`) inside the Branches & Tags pane.
/// `Local` is open by default; `Remote` and `Tags` remain closed until clicked.
pub(super) fn render_branches_tab_bar(
    active_tab: BranchesTab,
    counts: (usize, usize, usize),
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let (local_cnt, remote_cnt, tags_cnt) = counts;

    div()
        .min_h(rems(1.5))
        .w_full()
        .px(px(4.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .child(tab_pill(
            "br-tab-local",
            format!("{} ({local_cnt})", cat.t("branches.tab_local")),
            BranchesTab::Local,
            active_tab == BranchesTab::Local,
            p,
            cx,
        ))
        .child(tab_pill(
            "br-tab-remote",
            format!("{} ({remote_cnt})", cat.t("branches.tab_remote")),
            BranchesTab::Remote,
            active_tab == BranchesTab::Remote,
            p,
            cx,
        ))
        .child(tab_pill(
            "br-tab-tags",
            format!("{} ({tags_cnt})", cat.t("branches.tab_tags")),
            BranchesTab::Tags,
            active_tab == BranchesTab::Tags,
            p,
            cx,
        ))
}

fn tab_pill(
    id: &'static str,
    label: String,
    target: BranchesTab,
    is_active: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .min_w(px(0.0))
        .px(px(4.0))
        .py(px(1.5))
        .rounded(px(3.0))
        .cursor_pointer()
        .text_size(rems(0.65625))
        .overflow_hidden()
        .whitespace_nowrap()
        .bg(if is_active {
            accent
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(if is_active { accent_fg } else { muted })
        .hover(move |s| if is_active { s.bg(accent) } else { s.bg(hover) })
        .on_click(cx.listener(move |this, _, w, cx| {
            this.focus_pane(FocusedPane::Branches, w, cx);
            if let Some(tab) = this.active_tab_mut() {
                tab.branches_tab = target;
                tab.branches_scroll_handle
                    .scroll_to_item(0, ScrollStrategy::Top);
            }
            cx.notify();
        }))
        .child(label)
}
