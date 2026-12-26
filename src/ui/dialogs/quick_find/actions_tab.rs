use super::action_catalog::{PaletteCommand, all_palette_commands};
use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, v_virtual_list};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, size,
};
use std::rc::Rc;

const QUICK_FIND_ROW_HEIGHT: f32 = 26.0;

pub(crate) fn filtered_palette_commands(app: &PathFinderApp, cx: &Context<PathFinderApp>) -> Vec<PaletteCommand> {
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
    cmds
}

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
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
            .bg(if active { active_bg } else { gpui_kit::transparent_black() })
            .text_color(if active { fg } else { muted })
            .hover(move |s| if active { s } else { s.bg(hover).text_color(fg) })
            .on_click(cx.listener(move |this, _, w, cx| {
                if to_actions {
                    this.open_command_palette(w, cx);
                } else {
                    this.open_find_object(w, cx);
                }
            }))
            .when(active, |el| el.child(div().absolute().bottom_0().left_0().right_0().h(px(2.0)).bg(accent)))
            .child(label)
    };

    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(4.0))
        .border_b_1()
        .border_color(border)
        .child(tab_btn("qf-tab-objects", cat.t("palette.tab_objects").to_string(), !actions_active, false))
        .child(tab_btn("qf-tab-actions", cat.t("palette.tab_actions").to_string(), actions_active, true))
}

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let cmds = filtered_palette_commands(app, cx);
    let scroll = app.quick_find_scroll.clone();
    let list_el: AnyElement = if cmds.is_empty() {
        div()
            .id("cmd-palette-list")
            .debug_selector(|| "cmd-palette-list".to_string())
            .w_full()
            .border_1()
            .border_color(border)
            .rounded(px(4.0))
            .p(px(12.0))
            .text_xs()
            .text_color(muted)
            .child(t("palette.no_matches"))
            .into_any_element()
    } else {
        let len = cmds.len();
        let list_h = (len as f32 * QUICK_FIND_ROW_HEIGHT).clamp(QUICK_FIND_ROW_HEIGHT, 340.0);
        let meta: Rc<Vec<(&'static str, &'static str, String, String)>> =
            Rc::new(cmds.into_iter().map(|c| (c.id, c.category, c.label, c.shortcut)).collect());
        let row_sizes = Rc::new(vec![size(px(0.0), px(QUICK_FIND_ROW_HEIGHT)); len]);
        let vlist = v_virtual_list(cx.entity(), "cmd-palette-vlist", row_sizes, move |this, range, _, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let border = color_to_hsla(p.border);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let sel_idx = this.quick_find_selected_idx.min(meta.len().saturating_sub(1));
            let end = range.end.min(meta.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (idx, (cid, category, label, shortcut)) in meta.iter().enumerate().take(end).skip(range.start) {
                let on = idx == sel_idx;
                let id_str = *cid;
                out.push(
                    div()
                        .id(SharedString::from(format!("cmd-pal-{id_str}")))
                        .debug_selector(move || format!("cmd-pal-{id_str}"))
                        .w_full()
                        .h(px(QUICK_FIND_ROW_HEIGHT))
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
                        .bg(if on { sel_bg } else { gpui_kit::transparent_black() })
                        .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.quick_find_selected_idx = idx;
                            this.activate_quick_find_selection(window, cx);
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
                                .child(div().text_color(if on { sel_fg } else { fg }).child(label.clone()))
                                .child(
                                    div()
                                        .text_color(if on { sel_fg } else { muted })
                                        .child(format!("({category})")),
                                ),
                        )
                        .when(!shortcut.is_empty(), |el| {
                            el.child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(if on { sel_fg } else { muted })
                                    .child(shortcut.clone()),
                            )
                        }),
                );
            }
            out
        })
        .track_scroll(&scroll);
        div()
            .id("cmd-palette-list")
            .debug_selector(|| "cmd-palette-list".to_string())
            .relative()
            .w_full()
            .h(px(list_h))
            .overflow_hidden()
            .border_1()
            .border_color(border)
            .rounded(px(4.0))
            .child(vlist)
            .vertical_scrollbar(&scroll)
            .into_any_element()
    };

    (
        t("palette.command_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(render_quick_find_tabs(true, p, &cat, cx))
            .child(Input::new(&app.modal_input_1).small())
            .child(list_el)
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
