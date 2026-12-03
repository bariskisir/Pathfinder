use super::cells::render_fc_plain_cell;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Context, Entity, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    SharedString, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_plain_row(
    idx: usize,
    file_path: &str,
    line_no: u32,
    left_text: Option<&str>,
    right_text: Option<&str>,
    can_edit_right: bool,
    editing_line_input: Option<&Entity<InputState>>,
    row_h: f32,
    word_wrap: bool,
    show_line_numbers: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let empty_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let no_str = line_no.to_string();

    let left_pane = render_fc_plain_cell(
        file_path,
        left_text,
        &no_str,
        bg,
        empty_bg,
        fg,
        muted,
        word_wrap,
        show_line_numbers,
        p,
    );

    let right_pane: gpui_kit::AnyElement = if let Some(line_input) = editing_line_input {
        div()
            .size_full()
            .flex()
            .items_center()
            .bg(bg)
            .border_y_1()
            .border_color(color_to_hsla(p.focus_border))
            .child(
                div()
                    .w(px(4.0))
                    .h_full()
                    .flex_shrink_0()
                    .bg(color_to_hsla(p.gutter_added)),
            )
            .when(show_line_numbers, |el| {
                el.child(
                    div()
                        .w(px(44.0))
                        .pr(px(8.0))
                        .flex_shrink_0()
                        .line_height(px(18.0))
                        .text_right()
                        .text_color(muted)
                        .child(no_str.clone()),
                )
            })
            .when(!show_line_numbers, |el| {
                el.child(div().w(px(6.0)).flex_shrink_0())
            })
            .child(
                div()
                    .id("fc-right-editor")
                    .debug_selector(|| "fc-right-editor".to_string())
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .overflow_hidden()
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(fg)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_key_down(cx.listener(|this, evt: &KeyDownEvent, window, cx| {
                        this.handle_file_compare_inline_key(evt, window, cx);
                    }))
                    .child(
                        Input::new(line_input)
                            .appearance(false)
                            .bordered(false)
                            .focus_bordered(false)
                            .h_full(),
                    ),
            )
            .into_any_element()
    } else {
        render_fc_plain_cell(
            file_path,
            right_text,
            &no_str,
            bg,
            empty_bg,
            fg,
            muted,
            word_wrap,
            show_line_numbers,
            p,
        )
        .into_any_element()
    };

    let mut right_wrap = div()
        .id(SharedString::from(format!("fc-right-cell-{idx}")))
        .debug_selector(move || format!("fc-right-cell-{idx}"))
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .overflow_hidden();
    if can_edit_right && editing_line_input.is_none() {
        let target = Some(line_no as usize);
        right_wrap = right_wrap.cursor_text().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.start_file_compare_edit_at_line(target, window, cx);
            }),
        );
    }

    div()
        .id(SharedString::from(format!("fc-plain-{idx}")))
        .h(px(row_h))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .child(left_pane),
        )
        .child(
            div()
                .w(px(DIFF_GUTTER_WIDTH))
                .h_full()
                .flex_shrink_0()
                .border_x_1()
                .border_color(border)
                .bg(empty_bg),
        )
        .child(right_wrap.child(right_pane))
        .into_any_element()
}
