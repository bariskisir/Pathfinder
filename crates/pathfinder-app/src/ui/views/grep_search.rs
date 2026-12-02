use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_git::GrepMatch;

/// Fast repository-wide text/regex search powered by `git grep -n -I`.
pub fn render_grep_search_view(
    app: &mut PathFinderApp,
    query: String,
    case_insensitive: bool,
    use_regex: bool,
    matches: Vec<GrepMatch>,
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
        .px(px(10.0))
        .py(px(8.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .w(px(340.0))
                .child(Input::new(&app.modal_input_1).small()),
        )
        .child(pill_btn(
            "gr-ci".into(),
            format!(
                "{} {}",
                if case_insensitive { "☑" } else { "☐" },
                cat.t("grep.ignore_case")
            ),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::GrepSearch {
                        case_insensitive: ci,
                        ..
                    } = &mut tab.special_view
                {
                    *ci = !*ci;
                }
                cx.notify();
            }),
        ))
        .child(pill_btn(
            "gr-re".into(),
            format!(
                "{} {}",
                if use_regex { "☑" } else { "☐" },
                cat.t("grep.regex")
            ),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::GrepSearch { use_regex: re, .. } =
                        &mut tab.special_view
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
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.tf("grep.matches_count", &[("count", &match_count_s)])),
        );

    let mut list = div()
        .id("grep-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .p(px(8.0))
        .font_family("Consolas")
        .text_xs()
        .flex()
        .flex_col()
        .gap(px(2.0));

    if matches.is_empty() {
        list = list.child(
            div()
                .p(px(12.0))
                .text_color(muted)
                .child(if query.is_empty() {
                    cat.t("grep.enter_query").to_string()
                } else {
                    cat.t("grep.no_matches").to_string()
                }),
        );
    } else {
        for (idx, m) in matches.into_iter().enumerate() {
            let open_path = m.path.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("gr-row-{idx}")))
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_blame(Some(open_path.clone()), None, cx);
                    }))
                    .child(
                        div()
                            .w(px(260.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(accent)
                            .child(format!("{}:{}", m.path, m.line_number)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(fg)
                            .child(m.line_text),
                    ),
            );
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(title, &p, actions))
        .child(search_bar)
        .child(list)
}
