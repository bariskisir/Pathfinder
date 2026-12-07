use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_styled_code_text;
use gpui_kit::{FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px, rems};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{DiffLine, DiffLineKind, FileDiff, to_split_rows};

/// Extracts the focused `(old_line, new_line, cursor_line)` pair at `active_change_idx`
/// (or at `editing_line` when editing) for the bottom 2-row stacked inline-diff strip (Screenshot 184).
fn focused_change_pair(
    fd: Option<&FileDiff>,
    active_change_idx: usize,
    editing_line: Option<usize>,
) -> (Option<DiffLine>, Option<DiffLine>, usize) {
    let Some(fd) = fd else {
        return (None, None, editing_line.map_or(1, |l| l + 1));
    };

    let rows = to_split_rows(fd);
    let mut change_idx = 0usize;
    let mut in_change = false;
    let mut matched: Option<(Option<DiffLine>, Option<DiffLine>, usize)> = None;

    for row in rows {
        if row.hunk_header.is_some() {
            in_change = false;
            continue;
        }
        if let Some(el) = editing_line
            && row
                .right
                .as_ref()
                .and_then(|r| r.new_lineno)
                .is_some_and(|n| (n as usize) == el + 1)
        {
            return (row.left, row.right, el + 1);
        }

        let is_changed = row
            .left
            .as_ref()
            .is_some_and(|l| l.kind != DiffLineKind::Context)
            || row
                .right
                .as_ref()
                .is_some_and(|r| r.kind != DiffLineKind::Context);

        if is_changed {
            if !in_change {
                in_change = true;
                if change_idx == active_change_idx && matched.is_none() {
                    let lno = row
                        .right
                        .as_ref()
                        .and_then(|r| r.new_lineno)
                        .or_else(|| row.left.as_ref().and_then(|l| l.old_lineno))
                        .unwrap_or(1) as usize;
                    matched = Some((row.left, row.right, lno));
                }
                change_idx += 1;
            }
        } else {
            in_change = false;
        }
    }

    matched.unwrap_or((None, None, editing_line.map_or(1, |l| l + 1)))
}

/// Renders the bottom 2-row focused-line inline diff strip + 4-segment status bar
/// matching Screenshot 184 (`Ready | <scope> | <line>:1 | +<add> -<del>`).
#[allow(clippy::too_many_arguments)]
pub(super) fn render_inline_diff_and_status(
    path: &str,
    left_label: &str,
    right_label: &str,
    fd: Option<&FileDiff>,
    active_change_idx: usize,
    editing_line: Option<usize>,
    additions: usize,
    deletions: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let del_bg = color_to_hsla(p.diff_removed_line_bg);
    let add_bg = color_to_hsla(p.diff_inserted_line_bg);
    let del_word = color_to_hsla(p.diff_removed_word_bg);
    let add_word = color_to_hsla(p.diff_inserted_word_bg);

    let (old_opt, new_opt, cursor_line) = focused_change_pair(fd, active_change_idx, editing_line);

    let render_strip_line = |tag: &'static str,
                             row_bg: gpui_kit::Hsla,
                             word_bg: gpui_kit::Hsla,
                             tag_col: gpui_kit::Hsla,
                             line: Option<DiffLine>,
                             is_old: bool| {
        let (lno_str, code_el) = match line {
            Some(dl) => {
                let lno = if is_old { dl.old_lineno } else { dl.new_lineno };
                let s = lno.map(|n| n.to_string()).unwrap_or_default();
                let styled = render_styled_code_text(
                    path,
                    &dl.content,
                    &dl.inline_spans,
                    fg,
                    word_bg,
                    false,
                    p,
                )
                .into_any_element();
                (s, styled)
            }
            None => (
                String::new(),
                div().text_color(muted).child("—").into_any_element(),
            ),
        };
        div()
            .h(px(20.0))
            .w_full()
            .px(px(8.0))
            .bg(row_bg)
            .flex()
            .items_center()
            .gap(px(8.0))
            .font_family("Consolas")
            .text_xs()
            .child(
                div()
                    .w(px(14.0))
                    .flex_shrink_0()
                    .font_weight(FontWeight::BOLD)
                    .text_color(tag_col)
                    .child(tag),
            )
            .child(
                div()
                    .w(px(38.0))
                    .flex_shrink_0()
                    .text_right()
                    .text_color(muted)
                    .child(lno_str),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(fg)
                    .child(code_el),
            )
    };

    let inline_strip = div()
        .id("fc-inline-diff-strip")
        .debug_selector(|| "fc-inline-diff-strip".to_string())
        .w_full()
        .flex_shrink_0()
        .border_t_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(render_strip_line(
            "−",
            del_bg,
            del_word,
            color_to_hsla(p.git_deleted),
            old_opt,
            true,
        ))
        .child(render_strip_line(
            "+",
            add_bg,
            add_word,
            color_to_hsla(p.git_added),
            new_opt,
            false,
        ));

    let status_bar = div()
        .id("fc-status-bar")
        .debug_selector(|| "fc-status-bar".to_string())
        .h(px(22.0))
        .w_full()
        .flex_shrink_0()
        .px(px(8.0))
        .bg(panel_bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .text_size(rems(0.6875))
        .text_color(muted)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(cat.t("status.ready").to_string())
                .child(div().w(px(1.0)).h(px(12.0)).bg(border))
                .child(format!("{left_label} ↔ {right_label}")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(format!("{cursor_line}:1"))
                .child(div().w(px(1.0)).h(px(12.0)).bg(border))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(
                            div()
                                .text_color(color_to_hsla(p.git_added))
                                .child(format!("+{additions}")),
                        )
                        .child(
                            div()
                                .text_color(color_to_hsla(p.git_deleted))
                                .child(format!("-{deletions}")),
                        ),
                ),
        );

    div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(inline_strip)
        .child(status_bar)
}
