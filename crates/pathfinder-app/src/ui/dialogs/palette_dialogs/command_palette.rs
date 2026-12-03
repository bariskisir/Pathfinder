use super::command_list::all_palette_commands;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, secondary_btn};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);
    let badge_bg = color_to_hsla(p.widget_bg);

    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let cmds: Vec<_> = all_palette_commands(app)
        .into_iter()
        .filter(|c| {
            query.is_empty()
                || c.label.to_lowercase().contains(&query)
                || c.category.to_lowercase().contains(&query)
                || c.shortcut.to_lowercase().contains(&query)
        })
        .take(28)
        .collect();

    let mut list = div()
        .id("cmd-palette-list")
        .debug_selector(|| "cmd-palette-list".to_string())
        .w_full()
        .max_h(px(340.0))
        .overflow_y_scroll()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col();

    if cmds.is_empty() {
        list = list.child(
            div()
                .p(px(12.0))
                .text_xs()
                .text_color(muted)
                .child(t("palette.no_matches")),
        );
    } else {
        for c in cmds {
            let cid = c.id;
            let run = c.run;
            list = list.child(
                div()
                    .id(SharedString::from(format!("cmd-pal-{cid}")))
                    .debug_selector(move || format!("cmd-pal-{cid}"))
                    .w_full()
                    .h(px(28.0))
                    .px(px(8.0))
                    .border_b_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .text_xs()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.modal = ActiveModal::None;
                        run(this, window, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .px(px(5.0))
                                    .py(px(1.0))
                                    .rounded(px(3.0))
                                    .bg(badge_bg)
                                    .text_color(accent)
                                    .child(c.category),
                            )
                            .child(div().text_color(fg).child(c.label)),
                    )
                    .when(!c.shortcut.is_empty(), |el| {
                        el.child(
                            div()
                                .font_family("Consolas")
                                .text_color(muted)
                                .child(c.shortcut),
                        )
                    }),
            );
        }
    }

    (
        t("palette.command_title"),
        580.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("palette.command_filter"),
                &app.modal_input_1,
                muted,
            ))
            .child(list)
            .child(div().flex().justify_end().child(secondary_btn(
                "cmd-pal-close",
                t("common.close"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
