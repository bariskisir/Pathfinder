use super::meta::blame_row_meta;
use crate::state::{ActiveSpecialView, ContextMenuTarget, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::{author_initials, format_compact_age};
use crate::ui::working_tree::syntax_token_color;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::{PathFinderPalette, SyntaxTokenKind, highlight_line};
use pathfinder_git::BlameLine;

pub(super) const BLAME_LINE_ROW_HEIGHT: f32 = 20.0;

/// Renders a single Blame line with the compact Screenshot 185 deduplicated run gutter:
/// `<short_sha> <author_initials> <compact_age> | <lineno> <code>`
pub(super) fn render_blame_row(
    lines: &[BlameLine],
    idx: usize,
    is_sel: bool,
    is_highlighted: bool,
    path_for_syntax: &str,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let hl_bg = color_to_hsla(p.diff_inserted_line_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let line = &lines[idx];
    let meta = blame_row_meta(lines, idx);
    let commit_hash_click = line.commit_hash.clone();
    let path_ctx = path_for_syntax.to_string();
    let hash_ctx = line.commit_hash.clone();
    let short_ctx = line.short_hash.clone();
    let summary_ctx = line.summary.clone();
    let prev_ctx = line.previous_commit.clone();
    let is_uncommitted = meta.is_uncommitted;
    let is_run_start = meta.is_run_start;

    let initials_cell = if is_run_start && !meta.author.is_empty() {
        author_initials(&meta.author)
    } else {
        String::new()
    };
    let age_cell = if is_run_start {
        format_compact_age(line.author_time)
    } else {
        String::new()
    };
    let tip = if is_uncommitted {
        "Uncommitted changes".to_string()
    } else {
        format!(
            "{} · {} · {} — {}",
            line.short_hash,
            line.author,
            super::meta::format_blame_date(line.author_time),
            line.summary
        )
    };

    let code_fg = if is_sel { sel_fg } else { fg };
    let tokens = if is_sel {
        Vec::new()
    } else {
        highlight_line(path_for_syntax, &line.content)
    };
    let code_cell = if tokens.len() <= 1
        && tokens
            .first()
            .is_none_or(|(k, _)| *k == SyntaxTokenKind::Plain)
    {
        div()
            .flex_1()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_color(code_fg)
            .child(line.content.clone())
    } else {
        let mut code_row = div()
            .flex_1()
            .flex()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_color(code_fg);
        for (kind, text) in tokens {
            let col = syntax_token_color(kind, code_fg, p);
            code_row = code_row.child(div().text_color(col).child(text));
        }
        code_row
    };

    div()
        .id(SharedString::from(format!("bl-line-{idx}")))
        .debug_selector(move || format!("bl-line-{idx}"))
        .h(px(BLAME_LINE_ROW_HEIGHT))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .font_family("Consolas")
        .text_xs()
        .when(is_run_start && idx > 0, |el| {
            el.border_t_1().border_color(border.opacity(0.6))
        })
        .bg(if is_sel {
            sel_bg
        } else if is_highlighted {
            hl_bg
        } else {
            bg
        })
        .text_color(if is_sel { sel_fg } else { fg })
        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
            this.special_view_focus = SplitFocusArea::Code;
            this.focus_special_view_root(w, cx);
            if let Some(tab) = this.active_tab_mut()
                && let ActiveSpecialView::Blame { selected_line, .. } = &mut tab.special_view
            {
                *selected_line = Some(idx);
            }
            if evt.click_count() >= 2 && !is_uncommitted {
                this.inspect_commit_popup(commit_hash_click.clone(), cx);
            } else {
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::Blame { selected_line, .. } = &mut tab.special_view
                {
                    *selected_line = Some(idx);
                }
                if !is_uncommitted {
                    this.open_context_menu(
                        ContextMenuTarget::BlameLine {
                            path: path_ctx.clone(),
                            commit_hash: hash_ctx.clone(),
                            short_hash: short_ctx.clone(),
                            summary: summary_ctx.clone(),
                            previous_commit: prev_ctx.clone(),
                        },
                        evt.position,
                        cx,
                    );
                } else {
                    cx.notify();
                }
            }),
        )
        .child(
            div()
                .w(px(58.0))
                .flex_shrink_0()
                .when(is_run_start, |el| {
                    el.debug_selector(move || format!("bl-run-start-{idx}"))
                })
                .text_color(if is_sel { sel_fg } else { accent })
                .child(meta.short_hash),
        )
        .child(
            div()
                .w(px(28.0))
                .flex_shrink_0()
                .text_center()
                .text_color(if is_sel { sel_fg } else { muted })
                .child(initials_cell),
        )
        .child(
            div()
                .w(px(34.0))
                .h_full()
                .flex()
                .items_center()
                .justify_end()
                .flex_shrink_0()
                .pr(px(6.0))
                .border_r_1()
                .border_color(border)
                .whitespace_nowrap()
                .text_color(if is_sel { sel_fg } else { muted })
                .child(age_cell),
        )
        .child(
            div()
                .w(px(38.0))
                .flex_shrink_0()
                .text_right()
                .text_color(if is_sel { sel_fg } else { muted })
                .child(format!("{}", line.lineno)),
        )
        .child(code_cell)
}
