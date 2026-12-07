use crate::state::{FocusedPane, LOG_PAGE_SIZE, LogRefScope, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::changes::underlined_toggle;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, ScrollStrategy,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};

/// Combined `Graph` panel header bar matching Screenshot 183:
/// Left `Graph` tab + Right compact `Filter` input, `.*` regex toggle, ref scope / sort toggles,
/// pagination controls, and jump-to-HEAD home button.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_graph_header(
    app: &PathFinderApp,
    loaded_count: usize,
    page_offset: usize,
    has_more: bool,
    loading_more: bool,
    first_parent: bool,
    date_order: bool,
    ref_scope: &LogRefScope,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let range_text = if loaded_count == 0 {
        let zero = "0".to_string();
        cat.tf("log.commits_loaded", &[("loaded", &zero)])
    } else {
        let start_s = (page_offset + 1).to_string();
        let end_s = (page_offset + loaded_count).to_string();
        let suffix = if has_more { "+" } else { "" };
        format!(
            "{}{suffix}",
            cat.tf("log.page_range", &[("start", &start_s), ("end", &end_s)])
        )
    };
    let page_sz_s = LOG_PAGE_SIZE.to_string();
    let checked_count = app.active_tab().map_or(0, |t| t.log_checked_refs.len());
    let is_all_refs = *ref_scope == LogRefScope::AllRefs && checked_count == 0;
    let is_head_only = *ref_scope == LogRefScope::CurrentBranch && checked_count == 0;
    let selected_ref_name = match ref_scope {
        LogRefScope::SelectedRef(r) => Some(r.clone()),
        LogRefScope::AllRefs | LogRefScope::CurrentBranch => None,
    };
    let use_regex = app.settings.log_filter_regex;
    let regex_tip = cat.t("files.regex_filter").to_string();
    let head_tip = cat.t("log.jump_head").to_string();

    let right_controls = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .w(px(165.0))
                .child(Input::new(&app.log_search_input).xsmall()),
        )
        .child(
            div()
                .id("log-btn-regex")
                .debug_selector(|| "log-btn-regex".to_string())
                .relative()
                .h(px(22.0))
                .px(px(5.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .font_family("Consolas")
                .text_xs()
                .text_color(if use_regex { fg } else { muted })
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(regex_tip.clone()).build(w, cx))
                .on_click(cx.listener(|a, _, _, cx| {
                    a.settings.log_filter_regex = !a.settings.log_filter_regex;
                    a.persist_settings();
                    cx.notify();
                }))
                .child(".*")
                .when(use_regex, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(3.0))
                            .right(px(3.0))
                            .h(px(2.0))
                            .bg(accent),
                    )
                }),
        )
        .child(
            div()
                .id("log-run-search")
                .debug_selector(|| "log-run-search".to_string())
                .w(px(21.0))
                .h(px(21.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, _, cx| this.load_log_page_async(0, cx)))
                .child(Icon::new(IconName::Search).size(px(12.0)).text_color(fg)),
        )
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "log-scope-all",
            cat.t("log.all_refs").to_string(),
            is_all_refs,
            p,
            cx,
            Box::new(|a, cx| a.set_log_ref_scope(LogRefScope::AllRefs, cx)),
        ))
        .child(underlined_toggle(
            "log-scope-head",
            cat.t("log.current_branch").to_string(),
            is_head_only,
            p,
            cx,
            Box::new(|a, cx| a.set_log_ref_scope(LogRefScope::CurrentBranch, cx)),
        ))
        .when(checked_count > 0, |el| {
            el.child(
                div()
                    .id("log-scope-checked")
                    .debug_selector(|| "log-scope-checked".to_string())
                    .px(px(5.0))
                    .py(px(1.5))
                    .rounded(px(3.0))
                    .bg(accent)
                    .text_color(accent_fg)
                    .text_size(rems(0.6875))
                    .cursor_pointer()
                    .on_click(cx.listener(|a, _, _, cx| {
                        a.set_log_ref_scope(LogRefScope::AllRefs, cx);
                    }))
                    .child(format!("✓ {checked_count} ×")),
            )
        })
        .when_some(selected_ref_name, |el, rname| {
            el.child(
                div()
                    .id("log-scope-custom")
                    .debug_selector(|| "log-scope-custom".to_string())
                    .px(px(5.0))
                    .py(px(1.5))
                    .rounded(px(3.0))
                    .bg(accent)
                    .text_color(accent_fg)
                    .text_size(rems(0.6875))
                    .cursor_pointer()
                    .on_click(cx.listener(|a, _, _, cx| {
                        a.set_log_ref_scope(LogRefScope::AllRefs, cx);
                    }))
                    .child(format!("{rname} ×")),
            )
        })
        .child(underlined_toggle(
            "log-first-parent",
            cat.t("log.first_parent").to_string(),
            first_parent,
            p,
            cx,
            Box::new(|a, cx| {
                if let Some(tab) = a.active_tab_mut() {
                    tab.log_first_parent = !tab.log_first_parent;
                    tab.log_page_offset = 0;
                }
                a.load_log_page_async(0, cx);
            }),
        ))
        .child(underlined_toggle(
            "log-sort-order",
            if date_order {
                cat.t("log.sort_date").to_string()
            } else {
                cat.t("log.sort_topo").to_string()
            },
            date_order,
            p,
            cx,
            Box::new(PathFinderApp::toggle_log_date_order),
        ))
        .when(page_offset > 0, |el| {
            el.child(
                div()
                    .id("log-page-first")
                    .debug_selector(|| "log-page-first".to_string())
                    .px(px(4.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_size(rems(0.6875))
                    .text_color(if loading_more { muted } else { fg })
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _, _, cx| this.load_first_log_page(cx)))
                    .child("« 1"),
            )
            .child(
                div()
                    .id("log-page-prev")
                    .debug_selector(|| "log-page-prev".to_string())
                    .px(px(4.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_size(rems(0.6875))
                    .text_color(if loading_more { muted } else { fg })
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _, _, cx| this.load_prev_log_page(cx)))
                    .child(cat.tf("log.prev_page", &[("count", &page_sz_s)])),
            )
        })
        .when(has_more, |el| {
            el.child(
                div()
                    .id("log-page-next")
                    .debug_selector(|| "log-page-next".to_string())
                    .px(px(4.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_size(rems(0.6875))
                    .text_color(if loading_more { muted } else { fg })
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _, _, cx| this.load_next_log_page(cx)))
                    .child(if loading_more {
                        cat.t("common.loading").to_string()
                    } else {
                        cat.tf("log.next_page", &[("count", &page_sz_s)])
                    }),
            )
        })
        .child(
            div()
                .text_size(rems(0.6875))
                .text_color(muted)
                .whitespace_nowrap()
                .child(range_text),
        )
        .child(
            div()
                .id("log-jump-head")
                .debug_selector(|| "log-jump-head".to_string())
                .w(px(21.0))
                .h(px(21.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(head_tip.clone()).build(w, cx))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(tab) = this.active_tab_mut() {
                        tab.log_scroll_handle.scroll_to_item(0, ScrollStrategy::Top);
                        if let Some(first_hash) =
                            tab.log_graph.first().map(|r| r.commit.hash.clone())
                        {
                            this.select_commit_async(first_hash, cx);
                            return;
                        }
                    }
                    cx.notify();
                }))
                .child(Icon::new(IconName::House).size(px(12.0)).text_color(muted)),
        )
        .into_any_element();

    render_pane_tab_header(
        vec![PaneTabSpec {
            id: "pane-tab-graph",
            label: cat.t("pane.graph").to_string(),
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::LogGraph;
                cx.notify();
            })),
            on_close: None,
        }],
        app.focused_pane == FocusedPane::LogGraph,
        Some(right_controls),
        p,
        cx,
    )
}
