use super::IE_GUTTER_WIDTH;
use super::model::{IeCell, IeChangeKind, IeRow};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::OVERVIEW_RULER_WIDTH;
use crate::ui::views::render_styled_code_text;
use crate::ui::widgets::AppActionFn;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Context, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

const IE_LINE_NO_W: f32 = 40.0;
pub(super) const IE_ROW_HEIGHT: f32 = 19.0;

fn with_alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = a;
    c
}

fn band_bg_and_word(kind: IeChangeKind, p: &PathFinderPalette) -> (Hsla, Hsla, Hsla) {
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
        .font_family("Consolas")
        .text_xs()
        .line_height(px(18.0))
        .text_color(fg);
    let input = Styled::h(input, px(18.0));
    div()
        .id("ie-inline-editor")
        .debug_selector(|| "ie-inline-editor".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h(px(18.0))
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
fn render_pane_cell(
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
    let ln_highlight_bg = with_alpha(
        color_to_hsla(p.accent_blue),
        if p.mode.is_dark() { 0.24 } else { 0.16 },
    );

    let (row_bg, word_bg) = match cell {
        Some(c) if inline_input.is_some() && c.kind == IeChangeKind::Context => (
            color_to_hsla(if p.mode.is_dark() {
                p.list_hover_bg
            } else {
                p.quick_input_bg
            }),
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
    let lno_bg = if is_focused_line || inline_input.is_some() {
        ln_highlight_bg
    } else {
        gpui_kit::transparent_black()
    };
    let lno_fg = if is_focused_line || inline_input.is_some() {
        color_to_hsla(p.line_number_active_fg)
    } else {
        muted
    };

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
                let pane_w =
                    ((vw - OVERVIEW_RULER_WIDTH - 12.0 - IE_GUTTER_WIDTH * 2.0) / 3.0).max(0.0);
                let code_x = pane_w
                    + IE_GUTTER_WIDTH
                    + if show_line_numbers {
                        IE_LINE_NO_W + 4.0
                    } else {
                        6.0
                    };
                let click_x = (f32::from(evt.position.x) - code_x + sx).max(0.0);
                this.start_index_editor_edit_at_line_x(
                    Some(target_line),
                    Some(click_x),
                    sx,
                    window,
                    cx,
                );
            }),
        );
    }

    let code_el = if let Some(line_input) = inline_input {
        render_inline_editor_input(line_input, fg, cx)
    } else if let Some(c) = cell {
        let styled =
            render_styled_code_text(file_path, &c.text, &c.inline_spans, fg, word_bg, false, p);
        div()
            .flex_1()
            .min_w(px(0.0))
            .pl(px(4.0))
            .pr(px(4.0))
            .overflow_hidden()
            .child(if scroll_x > 0.0 {
                div()
                    .ml(px(-scroll_x))
                    .whitespace_nowrap()
                    .child(styled)
                    .into_any_element()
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
                    .text_color(lno_fg)
                    .child(lno_str),
            )
        })
        .when(!show_line_numbers, |el| {
            el.child(div().w(px(6.0)).h_full().flex_shrink_0())
        })
        .child(code_el)
        .into_any_element()
}

struct TransferGutterArgs {
    gutter_key: String,
    btn_id: Option<String>,
    symbol: &'static str,
    block_bg: Hsla,
    top_border: Option<Hsla>,
    bot_border: Option<Hsla>,
    on_apply: Option<AppActionFn>,
}

fn render_transfer_gutter(
    args: TransferGutterArgs,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let TransferGutterArgs {
        gutter_key,
        btn_id,
        symbol,
        block_bg,
        top_border,
        bot_border,
        on_apply,
    } = args;
    let fg = color_to_hsla(p.tab_active_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let border = with_alpha(color_to_hsla(p.border), 0.55);

    div()
        .id(SharedString::from(gutter_key))
        .w(px(IE_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .border_x_1()
        .border_color(border)
        .bg(block_bg)
        .when_some(top_border, |el, c| el.border_t_1().border_color(c))
        .when_some(bot_border, |el, c| el.border_b_1().border_color(c))
        .flex()
        .items_center()
        .justify_center()
        .when_some(btn_id.zip(on_apply), |el, (id_str, handler)| {
            let dbg = id_str.clone();
            el.child(
                div()
                    .id(SharedString::from(id_str))
                    .debug_selector(move || dbg)
                    .w(px(20.0))
                    .h(px(16.0))
                    .rounded(px(2.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_weight(FontWeight::BOLD)
                    .text_color(fg)
                    .hover(move |s| s.bg(hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        cx.stop_propagation();
                        handler(this, w, cx);
                    }))
                    .child(symbol),
            )
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_index_editor_row(
    idx: usize,
    file_path: &str,
    row: &IeRow,
    active_change_idx: usize,
    focus_line_1based: usize,
    scroll_x: f32,
    show_line_numbers: bool,
    editing_line: Option<usize>,
    line_input: &Entity<InputState>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let base_bg = color_to_hsla(p.editor_bg);
    let left_kind = row
        .head
        .as_ref()
        .map(|c| c.kind)
        .filter(|k| *k != IeChangeKind::Context)
        .or_else(|| {
            row.index
                .as_ref()
                .map(|c| c.kind)
                .filter(|k| *k != IeChangeKind::Context)
        })
        .unwrap_or(IeChangeKind::Context);
    let right_kind = row
        .worktree
        .as_ref()
        .map(|c| c.kind)
        .filter(|k| *k != IeChangeKind::Context)
        .or_else(|| {
            row.index
                .as_ref()
                .map(|c| c.kind)
                .filter(|k| *k != IeChangeKind::Context)
        })
        .unwrap_or(IeChangeKind::Context);

    let is_left_block = row.left_block.is_some();
    let is_right_block = row.right_block.is_some();
    let is_active_change = row.change_id == Some(active_change_idx);

    let (l_band_bg, _, mut l_stroke) = band_bg_and_word(left_kind, p);
    let (r_band_bg, _, mut r_stroke) = band_bg_and_word(right_kind, p);
    if is_active_change {
        let act = with_alpha(color_to_hsla(p.focus_border), 0.78);
        if is_left_block {
            l_stroke = act;
        }
        if is_right_block {
            r_stroke = act;
        }
    }

    let l_top = (is_left_block && row.is_left_start).then_some(l_stroke);
    let l_bot = (is_left_block && row.is_left_end).then_some(l_stroke);
    let r_top = (is_right_block && row.is_right_start).then_some(r_stroke);
    let r_bot = (is_right_block && row.is_right_end).then_some(r_stroke);

    let center_top = l_top.or(r_top);
    let center_bot = l_bot.or(r_bot);
    let center_fallback = if is_left_block {
        l_band_bg
    } else if is_right_block {
        r_band_bg
    } else {
        base_bg
    };

    let idx_1b = row.index.as_ref().map(|c| c.line_no as usize);
    let is_ed = idx_1b.is_some_and(|n| editing_line == Some(n - 1));
    let is_focus_ln = idx_1b == Some(focus_line_1based);
    let click_target = idx_1b
        .or_else(|| {
            row.head
                .as_ref()
                .map(|c| c.line_no as usize)
                .or_else(|| row.worktree.as_ref().map(|c| c.line_no as usize))
        })
        .unwrap_or(1);

    let left_btn = (is_left_block && row.is_left_start).then(|| {
        let bid = row.left_block.unwrap_or(0);
        (
            format!("ie-left-block-{bid}"),
            Box::new(
                move |this: &mut PathFinderApp,
                      w: &mut gpui_kit::Window,
                      cx: &mut Context<PathFinderApp>| {
                    this.index_editor_apply_left_block(bid, w, cx);
                },
            ) as AppActionFn,
        )
    });
    let right_btn = (is_right_block && row.is_right_start).then(|| {
        let bid = row.right_block.unwrap_or(0);
        (
            format!("ie-right-block-{bid}"),
            Box::new(
                move |this: &mut PathFinderApp,
                      w: &mut gpui_kit::Window,
                      cx: &mut Context<PathFinderApp>| {
                    this.index_editor_apply_right_block(bid, w, cx);
                },
            ) as AppActionFn,
        )
    });

    div()
        .id(SharedString::from(format!("ie-row-{idx}")))
        .h(px(IE_ROW_HEIGHT))
        .w_full()
        .pr(px(12.0))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .font_family("Consolas")
        .text_xs()
        .child(render_pane_cell(
            format!("ie-h-{idx}"),
            file_path,
            row.head.as_ref(),
            if is_left_block { l_band_bg } else { base_bg },
            l_top,
            l_bot,
            show_line_numbers,
            scroll_x,
            false,
            None,
            None,
            p,
            cx,
        ))
        .child(render_transfer_gutter(
            TransferGutterArgs {
                gutter_key: format!("ie-lg-{idx}"),
                btn_id: left_btn.as_ref().map(|(id, _)| id.clone()),
                symbol: "»",
                block_bg: if is_left_block {
                    l_band_bg
                } else {
                    color_to_hsla(p.panel_bg)
                },
                top_border: l_top,
                bot_border: l_bot,
                on_apply: left_btn.map(|(_, f)| f),
            },
            p,
            cx,
        ))
        .child(render_pane_cell(
            format!("ie-c-{idx}"),
            file_path,
            row.index.as_ref(),
            center_fallback,
            center_top,
            center_bot,
            show_line_numbers,
            scroll_x,
            is_focus_ln,
            is_ed.then_some(line_input),
            Some((click_target, scroll_x)),
            p,
            cx,
        ))
        .child(render_transfer_gutter(
            TransferGutterArgs {
                gutter_key: format!("ie-rg-{idx}"),
                btn_id: right_btn.as_ref().map(|(id, _)| id.clone()),
                symbol: "«",
                block_bg: if is_right_block {
                    r_band_bg
                } else {
                    color_to_hsla(p.panel_bg)
                },
                top_border: r_top,
                bot_border: r_bot,
                on_apply: right_btn.map(|(_, f)| f),
            },
            p,
            cx,
        ))
        .child(render_pane_cell(
            format!("ie-w-{idx}"),
            file_path,
            row.worktree.as_ref(),
            if is_right_block { r_band_bg } else { base_bg },
            r_top,
            r_bot,
            show_line_numbers,
            scroll_x,
            false,
            None,
            None,
            p,
            cx,
        ))
        .into_any_element()
}
