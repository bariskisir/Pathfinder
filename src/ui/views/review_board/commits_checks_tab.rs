use crate::assets::PathfinderIcon;
use crate::foundation::open_url;
use crate::review::PullRequestDetail;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use crate::ui::widgets::pf_icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

pub(super) fn render_commits(app: &PathFinderApp, detail: &PullRequestDetail) -> impl IntoElement + use<> {
    let p = &app.palette;
    let cat = &app.catalog;
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);

    let scroll = app.review_ui.detail_scroll.clone();
    let mut list = div()
        .id("rb-commits-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(12.0))
        .pr(px(16.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

    if detail.commits.is_empty() {
        list = list.child(div().text_xs().text_color(muted).child(cat.t("review.no_commits").to_string()));
    } else {
        for (idx, c) in detail.commits.iter().enumerate() {
            let html = c.html_url.clone();
            let sha = c.sha.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("rb-cmt-{idx}")))
                    .debug_selector(move || format!("rb-cmt-{idx}"))
                    .flex_shrink_0()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(c.subject.clone()),
                            )
                            .child(div().text_xs().text_color(muted).child(format!("{} · {}", c.author, c.date))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id(SharedString::from(format!("rb-cmt-sha-{idx}")))
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(px(3.0))
                                    .bg(widget_bg)
                                    .text_xs()
                                    .text_color(accent)
                                    .cursor_pointer()
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(sha.clone()));
                                    })
                                    .child(c.short_sha.clone()),
                            )
                            .when_some(html, |el, url| {
                                el.child(pill_btn(
                                    SharedString::from(format!("rb-cmt-open-{idx}")),
                                    cat.t("review.open_web").to_string(),
                                    widget_bg,
                                    fg,
                                    move |_, _, _| {
                                        let _ = open_url(&url);
                                    },
                                ))
                            }),
                    ),
            );
        }
    }

    div().id("rb-commits-wrap").relative().size_full().overflow_hidden().child(list).vertical_scrollbar(&scroll)
}

pub(super) fn render_checks(app: &PathFinderApp, detail: &PullRequestDetail) -> impl IntoElement + use<> {
    let p = &app.palette;
    let cat = &app.catalog;
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);
    let warn_fg = color_to_hsla(p.warning_fg);

    let scroll = app.review_ui.detail_scroll.clone();
    let mut list = div()
        .id("rb-checks-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(12.0))
        .pr(px(16.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

    if detail.checks.is_empty() {
        list = list.child(div().text_xs().text_color(muted).child(cat.t("review.no_checks").to_string()));
    } else {
        for (idx, chk) in detail.checks.iter().enumerate() {
            let conclusion = chk.conclusion.as_deref().unwrap_or(&chk.status);
            let col = match conclusion {
                "success" | "neutral" | "skipped" => ok_fg,
                "failure" | "error" | "timed_out" | "cancelled" => err_fg,
                _ => warn_fg,
            };
            let html = chk.html_url.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("rb-chk-{idx}")))
                    .debug_selector(move || format!("rb-chk-{idx}"))
                    .flex_shrink_0()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().w(px(8.0)).h(px(8.0)).rounded(px(4.0)).bg(col))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(chk.name.clone()),
                            )
                            .when_some(chk.app_name.clone(), |el, app_name| {
                                el.child(div().text_xs().text_color(muted).child(app_name))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().text_xs().text_color(col).child(conclusion.to_string()))
                            .when_some(html, |el, url| {
                                el.child(
                                    div()
                                        .id(SharedString::from(format!("rb-chk-open-{idx}")))
                                        .px(px(6.0))
                                        .py(px(2.0))
                                        .rounded(px(3.0))
                                        .bg(widget_bg)
                                        .cursor_pointer()
                                        .on_click(move |_, _, _| {
                                            let _ = open_url(&url);
                                        })
                                        .child(pf_icon(PathfinderIcon::ExternalLink, 11.0, fg)),
                                )
                            }),
                    ),
            );
        }
    }

    div().id("rb-checks-wrap").relative().size_full().overflow_hidden().child(list).vertical_scrollbar(&scroll)
}
