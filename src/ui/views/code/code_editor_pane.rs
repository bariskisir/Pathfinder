use super::render_styled_code_text;
use crate::foundation::PathFinderPalette;
use crate::state::{DIFF_CODE_LINE_HEIGHT, DIFF_LINE_HEIGHT, PathFinderApp};
use crate::theme_bridge::{CODE_FONT_SIZE_REMS, active_mono_font_family, color_to_hsla};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Editor;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px,
    rems,
};

pub(crate) fn render_readonly_code_pane(
    id: &'static str,
    file_path: &str,
    content: &str,
    gutter_accent: Hsla,
    show_line_numbers: bool,
    word_wrap: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    let mut list = div().id(id).flex_1().w_full().h_full().bg(bg).overflow_y_scrollbar().py(px(3.0)).text_xs();

    for (idx, raw) in content.lines().take(4_000).enumerate() {
        let clean = raw.strip_suffix('\r').unwrap_or(raw);
        let lineno = (idx + 1).to_string();
        list =
            list.child(
                div()
                    .w_full()
                    .min_h(px(19.0))
                    .flex()
                    .items_stretch()
                    .child(div().w(px(4.0)).flex_shrink_0().bg(gutter_accent))
                    .when(show_line_numbers, |el| {
                        el.child(
                            div()
                                .w(px(38.0))
                                .pr(px(8.0))
                                .flex_shrink_0()
                                .font_family(active_mono_font_family())
                                .text_size(rems(CODE_FONT_SIZE_REMS))
                                .line_height(px(DIFF_CODE_LINE_HEIGHT))
                                .text_right()
                                .text_color(muted)
                                .child(lineno),
                        )
                    })
                    .when(!show_line_numbers, |el| el.child(div().w(px(6.0)).flex_shrink_0()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .pr(px(6.0))
                            .overflow_hidden()
                            .child(render_styled_code_text(file_path, clean, &[], fg, bg, word_wrap, p)),
                    ),
            );
    }

    list.into_any_element()
}

pub(crate) fn render_seamless_code_editor_pane(
    app: &PathFinderApp,
    id: &'static str,
    gutter_accent: Hsla,
    show_line_numbers: bool,
    p: &PathFinderPalette,
    cx: &Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let subtle = color_to_hsla(p.sidebar_bg);
    let editor_state = app.code_editor_input.read(cx);
    let line_count = editor_state.value().lines().count().clamp(1, 200_000);
    let scroll_y = f32::from(editor_state.scroll_offset().y);
    let row_h = DIFF_LINE_HEIGHT;
    let first_vis = ((-scroll_y) / row_h).floor().max(0.0) as usize;
    let end_vis = (first_vis + 120).min(line_count);
    let top_offset = scroll_y + (first_vis as f32) * row_h;

    let mut ln_inner = div().w_full().mt(px(top_offset)).flex().flex_col();
    for n in (first_vis + 1)..=end_vis {
        ln_inner = ln_inner.child(div().h(px(row_h)).line_height(px(row_h)).text_right().child(n.to_string()));
    }

    let ln_col = div()
        .w(px(42.0))
        .h_full()
        .flex_shrink_0()
        .overflow_hidden()
        .py(px(4.0))
        .pr(px(8.0))
        .bg(bg)
        .border_r_1()
        .border_color(subtle)
        .flex()
        .flex_col()
        .text_xs()
        .text_color(muted)
        .child(ln_inner);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .bg(bg)
        .overflow_hidden()
        .flex()
        .items_stretch()
        .child(div().w(px(4.0)).h_full().flex_shrink_0().bg(gutter_accent))
        .when(show_line_numbers, |el| el.child(ln_col))
        .child(div().flex_1().min_w(px(0.0)).h_full().bg(bg).text_xs().text_color(fg).child(
            Editor::new(&app.code_editor_input).appearance(false).bordered(false).small().h_full().text_xs(),
        ))
        .into_any_element()
}
