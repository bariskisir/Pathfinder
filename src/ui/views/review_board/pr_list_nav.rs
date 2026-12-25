use crate::state::{PathFinderApp, ReviewBoardState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

pub(super) fn render_search_bar(
    app: &PathFinderApp,
    p: &crate::foundation::PathFinderPalette,
    cat: &crate::foundation::Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let fg = color_to_hsla(p.editor_fg);
    div()
        .p(px(6.0))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().flex_1().min_w(px(0.0)).child(Input::new(&app.review_ui.search_input).small()))
        .child(pill_btn(
            "rb-search-submit".into(),
            cat.t("review.search_btn").to_string(),
            widget_bg,
            fg,
            cx.listener(|this, _, _, cx| this.submit_review_search(cx)),
        ))
}

pub(super) fn render_pagination_bar(
    state: &ReviewBoardState,
    p: &crate::foundation::PathFinderPalette,
    cat: &crate::foundation::Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let muted = color_to_hsla(p.muted_fg);
    let page = state.page.max(1);
    let can_prev = !state.loading && page > 1;
    let can_next = !state.loading && state.has_next_page;
    let page_label = match state.total_pages {
        Some(tp) => cat.tf("review.page_of_total", &[("page", &page.to_string()), ("total", &tp.to_string())]),
        None => cat.tf("review.page_label", &[("page", &page.to_string())]),
    };

    div()
        .id("rb-pagination")
        .debug_selector(|| "rb-pagination".to_string())
        .px(px(8.0))
        .py(px(6.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .text_xs()
        .child(page_nav_btn(
            "rb-page-prev",
            cat.t("review.page_prev").to_string(),
            can_prev,
            p,
            cx.listener(move |this, _, _, cx| this.set_review_page(page.saturating_sub(1), cx)),
        ))
        .child(div().text_color(muted).child(page_label))
        .child(page_nav_btn(
            "rb-page-next",
            cat.t("review.page_next").to_string(),
            can_next,
            p,
            cx.listener(move |this, _, _, cx| this.set_review_page(page.saturating_add(1), cx)),
        ))
}

fn page_nav_btn(
    id: &'static str,
    label: String,
    enabled: bool,
    p: &crate::foundation::PathFinderPalette,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> gpui_kit::AnyElement {
    let fg = if enabled { color_to_hsla(p.editor_fg) } else { color_to_hsla(p.muted_fg).opacity(0.45) };
    let bg = color_to_hsla(p.widget_bg);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .bg(if enabled { bg } else { bg.opacity(0.4) })
        .text_color(fg)
        .text_xs()
        .when(enabled, |el| el.cursor_pointer().on_click(on_click))
        .child(label)
        .into_any_element()
}

pub(super) fn hex_color_tint(hex: &str) -> Option<gpui_kit::Hsla> {
    let raw = hex.trim().trim_start_matches('#');
    if raw.len() != 6 {
        return None;
    }
    let val = u32::from_str_radix(raw, 16).ok()?;
    Some(gpui_kit::Hsla::from(gpui_kit::rgba((val << 8) | 0x38)))
}
