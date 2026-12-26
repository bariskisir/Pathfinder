mod row;

use crate::git::RebaseTodoItem;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};
use row::render_rebase_row;

pub fn render_interactive_rebase_view(
    app: &mut PathFinderApp,
    base_ref: String,
    items: Vec<RebaseTodoItem>,
    selected_idx: Option<usize>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.irebase_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let actions = div()
        .flex()
        .gap(px(6.0))
        .child(pill_btn(
            "ir-run".into(),
            cat.t("irebase.start").to_string(),
            accent,
            accent_fg,
            cx.listener(|this, _, _, cx| this.execute_interactive_rebase(cx)),
        ))
        .child(pill_btn(
            "ir-cancel".into(),
            cat.t("common.cancel").to_string(),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let ir_scroll = app.interactive_rebase_scroll.clone();
    let mut list = div()
        .id("ir-scroll")
        .debug_selector(|| "ir-scroll".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&ir_scroll)
        .p(px(10.0))
        .pr(px(16.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, w, cx| this.focus_special_view_root(w, cx)));

    for (idx, item) in items.into_iter().enumerate() {
        list = list.child(render_rebase_row(idx, item, selected_idx == Some(idx), &p, &cat, cx));
    }

    let short_base = crate::foundation::truncate_chars(&base_ref, 10);
    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(bg)
        .child(special_header(
            format!("{title} — {}", cat.tf("irebase.onto", &[("ref", short_base)])),
            &p,
            actions,
        ))
        .child(
            div()
                .id("ir-scroll-wrap")
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .child(list)
                .vertical_scrollbar(&ir_scroll),
        )
}
