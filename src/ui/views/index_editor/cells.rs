use super::*;

pub(super) fn with_alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = a;
    c
}

pub(super) fn band_bg_and_word(kind: IeChangeKind, p: &PathFinderPalette) -> (Hsla, Hsla, Hsla) {
    let base = color_to_hsla(p.editor_bg);
    match kind {
        IeChangeKind::Context => (base, base, gpui_kit::transparent_black()),
        IeChangeKind::Modified => (
            color_to_hsla(p.diff_modified_line_bg),
            color_to_hsla(p.diff_modified_word_bg),
            with_alpha(color_to_hsla(p.diff_modified_border), 0.72),
        ),
        IeChangeKind::Added => (
            color_to_hsla(p.diff_inserted_line_bg),
            color_to_hsla(p.diff_inserted_word_bg),
            with_alpha(color_to_hsla(p.gutter_added), 0.72),
        ),
        IeChangeKind::Removed => (
            color_to_hsla(p.diff_removed_line_bg),
            color_to_hsla(p.diff_removed_word_bg),
            with_alpha(color_to_hsla(p.gutter_deleted), 0.72),
        ),
    }
}

fn render_inline_editor_input(
    line_input: &Entity<InputState>,
    fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let input = Input::new(line_input)
        .appearance(false)
        .bordered(false)
        .focus_bordered(false)
        .p_0()
        .w_full()
        .font_family(crate::theme_bridge::active_mono_font_family())
        .text_size(rems(crate::theme_bridge::CODE_FONT_SIZE_REMS))
        .line_height(px(crate::state::DIFF_CODE_LINE_HEIGHT))
        .text_color(fg);
    let input = Styled::h(input, px(crate::state::DIFF_LINE_HEIGHT));
    div()
        .id("ie-inline-editor")
        .debug_selector(|| "ie-inline-editor".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h(px(crate::state::DIFF_LINE_HEIGHT))
        .pr(px(4.0))
        .overflow_hidden()
        .flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(|this, evt: &KeyDownEvent, window, cx| {
            this.handle_index_editor_inline_key(evt, window, cx);
        }))
        .child(input)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_pane_cell(
    cell_id: String,
    file_path: &str,
    cell: Option<&IeCell>,
    row_bg_fallback: Hsla,
    top_border: Option<Hsla>,
    bot_border: Option<Hsla>,
    show_line_numbers: bool,
    scroll_x: f32,
    is_focused_line: bool,
    inline_input: Option<&Entity<InputState>>,
    click_edit: Option<(usize, f32)>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let subtle_border = with_alpha(color_to_hsla(p.border), 0.45);
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let ln_highlight_bg = with_alpha(color_to_hsla(p.accent_blue), if p.mode.is_dark() { 0.24 } else { 0.16 });

    let (row_bg, word_bg) = match cell {
        Some(c) if inline_input.is_some() && c.kind == IeChangeKind::Context => (
            color_to_hsla(if p.mode.is_dark() { p.list_hover_bg } else { p.quick_input_bg }),
            color_to_hsla(p.editor_bg),
        ),
        Some(c) if c.kind != IeChangeKind::Context => {
            let (bg, wb, _) = band_bg_and_word(c.kind, p);
            (bg, wb)
        }
        Some(_) => (color_to_hsla(p.editor_bg), color_to_hsla(p.editor_bg)),
        None => (row_bg_fallback, empty_bg),
    };

    let lno_str = cell.map(|c| c.line_no.to_string()).unwrap_or_default();
    let lno_bg =
        if is_focused_line || inline_input.is_some() { ln_highlight_bg } else { gpui_kit::transparent_black() };
    let lno_fg =
        if is_focused_line || inline_input.is_some() { color_to_hsla(p.line_number_active_fg) } else { muted };

    let mut box_el = div()
        .id(SharedString::from(cell_id.clone()))
        .debug_selector(move || cell_id)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .overflow_hidden()
        .flex()
        .items_center()
        .bg(row_bg)
        .when_some(top_border, |el, col| el.border_t_1().border_color(col))
        .when_some(bot_border, |el, col| el.border_b_1().border_color(col));

    if let Some((target_line, sx)) = click_edit
        && inline_input.is_none()
    {
        box_el = box_el.cursor_text().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, evt: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let vw = f32::from(window.viewport_size().width);
                let pane_w = ((vw - OVERVIEW_RULER_WIDTH - 12.0 - IE_GUTTER_WIDTH * 2.0) / 3.0).max(0.0);
                let code_x = pane_w + IE_GUTTER_WIDTH + if show_line_numbers { IE_LINE_NO_W + 4.0 } else { 6.0 };
                let click_x = (f32::from(evt.position.x) - code_x + sx).max(0.0);
                this.start_index_editor_edit_at_line_x(Some(target_line), Some(click_x), sx, window, cx);
            }),
        );
    }

    let code_el = if let Some(line_input) = inline_input {
        render_inline_editor_input(line_input, fg, cx)
    } else if let Some(c) = cell {
        let styled = render_styled_code_text(file_path, &c.text, &c.inline_spans, fg, word_bg, false, p);
        div()
            .flex_1()
            .min_w(px(0.0))
            .pl(px(4.0))
            .pr(px(4.0))
            .overflow_hidden()
            .child(if scroll_x > 0.0 {
                div().ml(px(-scroll_x)).whitespace_nowrap().child(styled).into_any_element()
            } else {
                styled.into_any_element()
            })
            .into_any_element()
    } else {
        div().flex_1().min_w(px(0.0)).into_any_element()
    };

    box_el
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(IE_LINE_NO_W))
                    .h_full()
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .bg(lno_bg)
                    .border_r_1()
                    .border_color(subtle_border)
                    .flex()
                    .items_center()
                    .justify_end()
                    .font_family(crate::theme_bridge::active_mono_font_family())
                    .text_size(rems(crate::theme_bridge::CODE_FONT_SIZE_REMS))
                    .line_height(px(crate::state::DIFF_CODE_LINE_HEIGHT))
                    .text_color(lno_fg)
                    .child(lno_str),
            )
        })
        .when(!show_line_numbers, |el| el.child(div().w(px(6.0)).h_full().flex_shrink_0()))
        .child(code_el)
        .into_any_element()
}
