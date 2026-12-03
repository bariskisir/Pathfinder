use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn rs_radio_row(
    id: &'static str,
    label: String,
    selected: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_pick: impl Fn(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let bg = color_to_hsla(p.editor_bg);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .flex()
        .items_center()
        .gap(px(8.0))
        .py(px(3.0))
        .cursor_pointer()
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, w, cx| on_pick(this, w, cx)))
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(if selected { accent } else { border })
                .bg(bg)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(7.0))
                        .h(px(7.0))
                        .rounded(px(3.5))
                        .bg(if selected {
                            accent
                        } else {
                            gpui_kit::transparent_black()
                        }),
                ),
        )
        .child(label)
        .into_any_element()
}

pub(super) fn rs_check_row(
    id: &'static str,
    label: String,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_toggle: impl Fn(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>) + 'static,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let bg = color_to_hsla(p.editor_bg);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .flex()
        .items_center()
        .gap(px(8.0))
        .py(px(3.0))
        .cursor_pointer()
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, w, cx| on_toggle(this, w, cx)))
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked { accent } else { border })
                .bg(if checked { accent } else { bg })
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(accent_fg)
                .child(if checked { "✓" } else { "" }),
        )
        .child(label)
        .into_any_element()
}

pub(super) fn rs_chip_row(
    prefix: &'static str,
    options: &[(&'static str, String)],
    active: &str,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_select: impl Fn(&mut PathFinderApp, &'static str, &mut Window, &mut Context<PathFinderApp>)
    + Clone
    + 'static,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let widget = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let mut row = div().flex().flex_wrap().gap(px(5.0)).text_xs();
    for (val, label) in options {
        let v_copy = *val;
        let is_on = active.eq_ignore_ascii_case(v_copy);
        let id = format!(
            "{prefix}-{}",
            if v_copy.is_empty() { "default" } else { v_copy }
        );
        let dbg = id.clone();
        let handler = on_select.clone();
        row = row.child(
            div()
                .id(SharedString::from(id))
                .debug_selector(move || dbg.clone())
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if is_on { accent } else { border })
                .bg(if is_on { accent } else { widget })
                .text_color(if is_on { accent_fg } else { fg })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, w, cx| handler(this, v_copy, w, cx)))
                .child(label.clone()),
        );
    }
    row.into_any_element()
}
