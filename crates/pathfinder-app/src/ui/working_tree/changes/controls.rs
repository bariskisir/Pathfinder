use super::actions::render_trailing_actions;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppCtxFn;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette};
use pathfinder_git::DiffScope;

/// Renders an underlined text toggle (`Unified`, `Side by Side`, `Compact`,
/// `Word-Wrap`, `Ignore WS`) with a crisp 2px bottom accent underline when active.
pub(crate) fn underlined_toggle(
    id: &'static str,
    label: String,
    active: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_click: AppCtxFn,
) -> AnyElement {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .relative()
        .h(px(22.0))
        .px(px(5.0))
        .rounded(px(2.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(rems(0.6875))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .whitespace_nowrap()
        .text_color(if active { fg } else { muted })
        .hover(move |s| s.bg(hover).text_color(fg))
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .child(label)
        .when(active, |el| {
            el.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(3.0))
                    .right(px(3.0))
                    .h(px(2.0))
                    .bg(accent),
            )
        })
        .into_any_element()
}

/// Narrow left vertical scope rail (`WT / IDX / HD ◀`).
pub(super) fn render_scope_rail(
    scope: &DiffScope,
    has_stash_preview: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let panel_bg = color_to_hsla(p.panel_bg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let rail_btn = |id: &'static str, short: &'static str, tip: String, target: DiffScope| {
        let on = *scope == target && !has_stash_preview;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .relative()
            .w_full()
            .py(px(7.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(1.0))
            .cursor_pointer()
            .text_size(rems(0.5625))
            .font_weight(if on {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if on { fg } else { muted })
            .hover(move |s| s.bg(hover).text_color(fg))
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.set_diff_scope(target.clone(), cx)))
            .when(on, |el| {
                el.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(2.0))
                        .bottom(px(2.0))
                        .w(px(2.0))
                        .bg(accent),
                )
            })
            .child(short)
            .when(on, |el| el.child(div().text_color(accent).child("◀")))
    };

    div()
        .w(px(26.0))
        .h_full()
        .flex_shrink_0()
        .bg(panel_bg)
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .items_center()
        .pt(px(4.0))
        .gap(px(2.0))
        .child(rail_btn(
            "sc-wt-idx",
            "WT",
            cat.t("changes.wt_index").to_string(),
            DiffScope::WorkingTreeVsIndex,
        ))
        .child(rail_btn(
            "sc-idx-hd",
            "IDX",
            cat.t("changes.index_head").to_string(),
            DiffScope::IndexVsHead,
        ))
        .child(rail_btn(
            "sc-wt-hd",
            "HD",
            cat.t("changes.wt_head").to_string(),
            DiffScope::WorkingTreeVsHead,
        ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_changes_controls(
    app: &PathFinderApp,
    scope: &DiffScope,
    has_diff_lines: bool,
    diff_stats: Option<(usize, usize, usize)>,
    diff_mode: DiffViewMode,
    diff_compact: bool,
    word_wrap: bool,
    ignore_ws: bool,
    ctx_lines: u32,
    file_eol: Option<&'static str>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);

    let prev_tip = t("menu.view.prev_change");
    let next_tip = t("menu.view.next_change");
    let reload_tip = t("toolbar.refresh");

    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(3.0))
        .when_some(diff_stats, |el, (add, del, modified)| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.0))
                    .pr(px(4.0))
                    .text_size(rems(0.6875))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(add > 0 || (del == 0 && modified == 0), |s| {
                        s.child(
                            div()
                                .text_color(color_to_hsla(p.git_added))
                                .child(format!("+{add}")),
                        )
                    })
                    .when(del > 0 || (add == 0 && modified == 0), |s| {
                        s.child(
                            div()
                                .text_color(color_to_hsla(p.git_deleted))
                                .child(format!("-{del}")),
                        )
                    })
                    .when(modified > 0, |s| {
                        s.child(
                            div()
                                .text_color(color_to_hsla(p.git_modified))
                                .child(format!("~{modified}")),
                        )
                    }),
            )
            .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        })
        .child(underlined_toggle(
            "diff-mode-unified",
            t("changes.unified"),
            diff_mode == DiffViewMode::Unified,
            p,
            cx,
            Box::new(|this, cx| this.toggle_diff_view_mode(DiffViewMode::Unified, cx)),
        ))
        .child(underlined_toggle(
            "diff-mode-toggle",
            t("changes.side_by_side"),
            diff_mode == DiffViewMode::Split,
            p,
            cx,
            Box::new(|this, cx| {
                let next = if this.settings.diff_mode == DiffViewMode::Unified {
                    DiffViewMode::Split
                } else {
                    DiffViewMode::Unified
                };
                this.toggle_diff_view_mode(next, cx);
            }),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "diff-compact-btn",
            t("changes.compact"),
            diff_compact,
            p,
            cx,
            Box::new(PathFinderApp::toggle_diff_compact),
        ))
        .child(underlined_toggle(
            "diff-wrap-btn",
            t("changes.word_wrap"),
            word_wrap,
            p,
            cx,
            Box::new(PathFinderApp::toggle_diff_word_wrap),
        ))
        .when(diff_compact, |el| {
            el.child(
                div()
                    .id("diff-ctx-btn")
                    .debug_selector(|| "diff-ctx-btn".to_string())
                    .h(px(22.0))
                    .px(px(4.0))
                    .rounded(px(2.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(rems(0.6875))
                    .text_color(muted)
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_diff_context_lines(cx)))
                    .child(format!("U{ctx_lines}")),
            )
        })
        .child(underlined_toggle(
            "diff-ws-btn",
            t("changes.ignore_ws"),
            ignore_ws,
            p,
            cx,
            Box::new(PathFinderApp::toggle_ignore_whitespace),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(
            div()
                .id("diff-reload-btn")
                .w(px(20.0))
                .h(px(20.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(reload_tip.clone()).build(w, cx))
                .on_click(cx.listener(|this, _, _, cx| this.reload_active_diff_async(cx)))
                .child(
                    Icon::new(IconName::RefreshCw)
                        .size(px(11.0))
                        .text_color(muted),
                ),
        )
        .child(
            div()
                .id("diff-prev-btn")
                .w(px(20.0))
                .h(px(20.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(prev_tip.clone()).build(w, cx))
                .on_click(cx.listener(|this, _, _, cx| this.navigate_diff_change(-1, cx)))
                .child(
                    Icon::new(IconName::ArrowUp)
                        .size(px(11.0))
                        .text_color(muted),
                ),
        )
        .child(
            div()
                .id("diff-next-btn")
                .w(px(20.0))
                .h(px(20.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(next_tip.clone()).build(w, cx))
                .on_click(cx.listener(|this, _, _, cx| this.navigate_diff_change(1, cx)))
                .child(
                    Icon::new(IconName::ArrowDown)
                        .size(px(11.0))
                        .text_color(muted),
                ),
        )
        .child(render_trailing_actions(file_eol, p, cat, cx))
        .child(super::menu::render_changes_menu_btn(
            app,
            scope,
            has_diff_lines,
            p,
            cat,
            cx,
        ))
        .into_any_element()
}
