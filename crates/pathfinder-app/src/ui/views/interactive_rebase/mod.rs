mod row;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_git::RebaseTodoItem;
use row::render_rebase_row;

/// Visual Interactive Rebase editor (Pick / Reword / Edit / Squash / Fixup / Drop + reorder).
pub fn render_interactive_rebase_view(
    app: &mut PathFinderApp,
    base_ref: String,
    items: Vec<RebaseTodoItem>,
    _selected_idx: Option<usize>,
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

    let mut list = div()
        .id("ir-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

    for (idx, item) in items.into_iter().enumerate() {
        list = list.child(render_rebase_row(idx, item, &p, &cat, cx));
    }

    let short_base = pathfinder_core::truncate_chars(&base_ref, 10);
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(
            format!(
                "{title} — {}",
                cat.tf("irebase.onto", &[("ref", short_base)])
            ),
            &p,
            actions,
        ))
        .child(list)
}
