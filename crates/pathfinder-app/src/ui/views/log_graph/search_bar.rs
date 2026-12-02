use crate::state::{LOG_PAGE_SIZE, LogRefScope, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_search_bar(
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
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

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
    let is_all_refs = *ref_scope == LogRefScope::AllRefs;
    let is_head_only = *ref_scope == LogRefScope::CurrentBranch;
    let selected_ref_name = match ref_scope {
        LogRefScope::SelectedRef(r) => Some(r.clone()),
        _ => None,
    };

    div()
        .h(px(34.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .child(Icon::new(IconName::Search).size(px(14.0)).text_color(muted))
        .child(
            div()
                .w(px(260.0))
                .child(Input::new(&app.log_search_input).small()),
        )
        .child(pill_btn(
            "log-run-search".into(),
            cat.t("log.filter_graph").to_string(),
            accent,
            accent_fg,
            cx.listener(|this, _, _, cx| this.load_log_page_async(0, cx)),
        ))
        .child(pill_btn(
            "log-scope-all".into(),
            cat.t("log.all_refs").to_string(),
            if is_all_refs {
                accent
            } else {
                color_to_hsla(p.widget_bg)
            },
            if is_all_refs { accent_fg } else { muted },
            cx.listener(|this, _, _, cx| this.set_log_ref_scope(LogRefScope::AllRefs, cx)),
        ))
        .child(pill_btn(
            "log-scope-head".into(),
            cat.t("log.current_branch").to_string(),
            if is_head_only {
                accent
            } else {
                color_to_hsla(p.widget_bg)
            },
            if is_head_only { accent_fg } else { muted },
            cx.listener(|this, _, _, cx| this.set_log_ref_scope(LogRefScope::CurrentBranch, cx)),
        ))
        .when_some(selected_ref_name, |el, rname| {
            el.child(pill_btn(
                "log-scope-custom".into(),
                format!("⎇ {rname} ✕"),
                accent,
                accent_fg,
                cx.listener(|this, _, _, cx| this.set_log_ref_scope(LogRefScope::AllRefs, cx)),
            ))
        })
        .child(pill_btn(
            "log-first-parent".into(),
            format!(
                "{} {}",
                if first_parent { "☑" } else { "☐" },
                cat.t("log.first_parent")
            ),
            if first_parent {
                accent
            } else {
                color_to_hsla(p.widget_bg)
            },
            if first_parent { accent_fg } else { muted },
            cx.listener(|this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut() {
                    tab.log_first_parent = !tab.log_first_parent;
                    tab.log_page_offset = 0;
                }
                this.load_log_page_async(0, cx);
            }),
        ))
        .child(pill_btn(
            "log-sort-order".into(),
            if date_order {
                cat.t("log.sort_date").to_string()
            } else {
                cat.t("log.sort_topo").to_string()
            },
            if date_order {
                accent
            } else {
                color_to_hsla(p.widget_bg)
            },
            if date_order { accent_fg } else { muted },
            cx.listener(|this, _, _, cx| this.toggle_log_date_order(cx)),
        ))
        .when(page_offset > 0, |el| {
            el.child(pill_btn(
                "log-page-first".into(),
                "« 1".to_string(),
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_first_log_page(cx)),
            ))
            .child(pill_btn(
                "log-page-prev".into(),
                cat.tf("log.prev_page", &[("count", &page_sz_s)]),
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_prev_log_page(cx)),
            ))
        })
        .when(has_more, |el| {
            el.child(pill_btn(
                "log-page-next".into(),
                if loading_more {
                    cat.t("common.loading").to_string()
                } else {
                    cat.tf("log.next_page", &[("count", &page_sz_s)])
                },
                color_to_hsla(p.widget_bg),
                if loading_more { muted } else { fg },
                cx.listener(|this, _, _, cx| this.load_next_log_page(cx)),
            ))
        })
        .child(div().text_xs().text_color(muted).child(range_text))
}

pub(super) fn render_col_header(p: &PathFinderPalette, cat: &Catalog) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .h(px(22.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .bg(color_to_hsla(p.widget_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(div().flex_1().child(cat.t("log.col_graph_msg").to_string()))
        .child(
            div()
                .w(px(110.0))
                .child(cat.t("log.col_author").to_string()),
        )
        .child(div().w(px(62.0)).child(cat.t("log.col_commit").to_string()))
        .child(div().w(px(108.0)).child(cat.t("log.col_date").to_string()))
}
