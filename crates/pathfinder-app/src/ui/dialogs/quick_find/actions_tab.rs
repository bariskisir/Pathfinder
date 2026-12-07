//! Quick-Find `Actions` tab (`Find Command...`, `Ctrl+Shift+P`) with one-click switching
//! to the `Objects` tab (`Find Object...`).

use super::action_catalog::all_palette_commands;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use pathfinder_core::Catalog;
use pathfinder_core::PathFinderPalette;

/// Renders the shared `Objects | Actions` quick-finder tab strip.
pub(super) fn render_quick_find_tabs(
    actions_active: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let active_bg = color_to_hsla(p.editor_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let tab_btn = |id: &'static str, label: String, active: bool, to_actions: bool| {
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .relative()
            .px(px(12.0))
            .py(px(5.0))
            .rounded_t(px(4.0))
            .cursor_pointer()
            .text_xs()
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .bg(if active {
                active_bg
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if active { fg } else { muted })
            .hover(move |s| {
                if active {
                    s
                } else {
                    s.bg(hover).text_color(fg)
                }
            })
            .on_click(cx.listener(move |this, _, w, cx| {
                if to_actions {
                    this.open_command_palette(w, cx);
                } else {
                    this.open_find_object(w, cx);
                }
            }))
            .when(active, |el| {
                el.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(accent),
                )
            })
            .child(label)
    };

    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(4.0))
        .border_b_1()
        .border_color(border)
        .child(tab_btn(
            "qf-tab-objects",
            cat.t("palette.tab_objects").to_string(),
            !actions_active,
            false,
        ))
        .child(tab_btn(
            "qf-tab-actions",
            cat.t("palette.tab_actions").to_string(),
            actions_active,
            true,
        ))
}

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

    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let mut cmds: Vec<_> = all_palette_commands(app)
        .into_iter()
        .filter(|c| {
            query.is_empty()
                || c.label.to_lowercase().contains(&query)
                || c.category.to_lowercase().contains(&query)
                || c.shortcut.to_lowercase().contains(&query)
        })
        .collect();
    cmds.sort_by_key(|a| a.label.to_lowercase());
    cmds.truncate(60);

    let mut list = div()
        .id("cmd-palette-list")
        .debug_selector(|| "cmd-palette-list".to_string())
        .w_full()
        .max_h(px(340.0))
        .overflow_y_scrollbar()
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
                    .h(px(26.0))
                    .pl(px(10.0))
                    .pr(px(16.0))
                    .border_b_1()
                    .border_color(border.opacity(0.45))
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
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().text_color(fg).child(c.label))
                            .child(div().text_color(muted).child(format!("({})", c.category))),
                    )
                    .when(!c.shortcut.is_empty(), |el| {
                        el.child(
                            div()
                                .flex_shrink_0()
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
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(render_quick_find_tabs(true, p, &cat, cx))
            .child(Input::new(&app.modal_input_1).small())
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
