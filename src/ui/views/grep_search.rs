use crate::git::GrepMatch;
use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

#[allow(clippy::too_many_arguments)]
pub fn render_grep_search_view(
    app: &mut PathFinderApp,
    query: String,
    case_insensitive: bool,
    use_regex: bool,
    matches: Vec<GrepMatch>,
    selected_idx: Option<usize>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.grep_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let actions = div()
        .flex()
        .gap(px(6.0))
        .child(pill_btn(
            "gr-close".into(),
            app.t("common.close").to_string(),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let match_count_s = matches.len().to_string();
    let search_bar = div()
        .flex_shrink_0()
        .px(px(10.0))
        .py(px(8.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().w(px(340.0)).child(Input::new(&app.modal_input_1).small()))
        .child(pill_btn(
            "gr-ci".into(),
            format!("{} {}", if case_insensitive { "☑" } else { "☐" }, cat.t("grep.ignore_case")),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::GrepSearch { case_insensitive: ci, .. } = &mut tab.special_view
                {
                    *ci = !*ci;
                }
                cx.notify();
            }),
        ))
        .child(pill_btn(
            "gr-re".into(),
            format!("{} {}", if use_regex { "☑" } else { "☐" }, cat.t("grep.regex")),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::GrepSearch { use_regex: re, .. } = &mut tab.special_view
                {
                    *re = !*re;
                }
                cx.notify();
            }),
        ))
        .child(pill_btn(
            "gr-run".into(),
            cat.t("common.search").to_string(),
            accent,
            accent_fg,
            cx.listener(|this, _, _, cx| this.execute_grep_search(cx)),
        ))
        .child(
            div().text_xs().text_color(muted).child(cat.tf("grep.matches_count", &[("count", &match_count_s)])),
        );

    let grep_scroll = app.grep_scroll.clone();
    let mut list = div()
        .id("grep-scroll")
        .debug_selector(|| "grep-scroll".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&grep_scroll)
        .p(px(8.0))
        .pr(px(14.0))
        .text_xs()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, w, cx| this.focus_special_view_root(w, cx)));

    if matches.is_empty() {
        list = list.child(div().p(px(12.0)).text_color(muted).child(if query.is_empty() {
            cat.t("grep.enter_query").to_string()
        } else {
            cat.t("grep.no_matches").to_string()
        }));
    } else {
        for (idx, m) in matches.into_iter().enumerate() {
            let is_sel = selected_idx == Some(idx);
            let open_path = m.path.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("gr-row-{idx}")))
                    .debug_selector(move || format!("gr-row-{idx}"))
                    .flex_shrink_0()
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .bg(if is_sel { sel_bg } else { gpui_kit::transparent_black() })
                    .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                    .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                        this.focus_special_view_root(w, cx);
                        if let Some(tab) = this.active_tab_mut()
                            && let ActiveSpecialView::GrepSearch { selected_idx: cur, .. } = &mut tab.special_view
                        {
                            *cur = Some(idx);
                        }
                        if evt.click_count() >= 2 {
                            this.open_blame(Some(open_path.clone()), None, cx);
                        } else {
                            cx.notify();
                        }
                    }))
                    .child(
                        div()
                            .w(px(260.0))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(if is_sel { sel_fg } else { accent })
                            .child(format!("{}:{}", m.path, m.line_number)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(if is_sel { sel_fg } else { fg })
                            .child(m.line_text),
                    ),
            );
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(bg)
        .child(special_header(title, &p, actions))
        .child(search_bar)
        .child(
            div()
                .id("grep-scroll-wrap")
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .child(list)
                .vertical_scrollbar(&grep_scroll),
        )
}
