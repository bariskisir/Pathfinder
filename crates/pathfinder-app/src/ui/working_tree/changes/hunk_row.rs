use crate::state::{DIFF_HUNK_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_hunk_header_row(
    idx: usize,
    h_idx: usize,
    header: &str,
    sel_count: usize,
    is_untracked_file: bool,
    untracked_path: &str,
    interactive_hunks: bool,
    is_wt: bool,
    is_staged: bool,
    p: &PathFinderPalette,
    cat_v: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hunk_bg = color_to_hsla(p.diff_hunk_bg);
    let hunk_fg = color_to_hsla(p.diff_hunk_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let (hidden_label, fn_ctx) = format_compact_hunk_label(h_idx, header, cat_v);

    let mut left_info = div()
        .flex_1()
        .min_w(px(0.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().text_color(muted).child(hidden_label));
    if interactive_hunks && !is_untracked_file {
        left_info = left_info.child(
            div()
                .id(SharedString::from(format!("diff-hk-expand-{idx}")))
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_color(hunk_fg)
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_diff_compact(cx)))
                .child(format!("▾ {}", cat_v.t("changes.show_context"))),
        );
    }
    if let Some(ctx) = fn_ctx {
        left_info = left_info.child(
            div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(hunk_fg)
                .child(ctx),
        );
    }

    let mut hunk_bar = div()
        .id(SharedString::from(format!("diff-hk-{idx}")))
        .h(px(DIFF_HUNK_HEIGHT))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .bg(hunk_bg)
        .border_y_1()
        .border_color(border)
        .font_family("Consolas")
        .text_xs()
        .flex()
        .items_center()
        .justify_between()
        .child(left_info);

    if interactive_hunks && (is_wt || is_staged) {
        let mut h_acts = div().flex().items_center().gap(px(5.0)).flex_shrink_0();
        if is_untracked_file {
            let up = untracked_path.to_string();
            h_acts = h_acts.child(
                div()
                    .id(SharedString::from(format!("stage-new-file-{h_idx}")))
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(accent)
                    .text_color(accent_fg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.stage_single_file(up.clone(), cx);
                    }))
                    .child(cat_v.t("changes.stage_file").to_string()),
            );
        } else if is_wt {
            if sel_count > 0 {
                let stage_lines_txt = format!("{} ({sel_count})", cat_v.t("changes.stage_lines"));
                h_acts = h_acts
                    .child(
                        div()
                            .id(SharedString::from(format!("stage-lines-{h_idx}")))
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(accent)
                            .text_color(accent_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.stage_selected_lines(h_idx, cx);
                            }))
                            .child(stage_lines_txt),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("disc-lines-{h_idx}")))
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(widget_bg)
                            .text_color(err_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.discard_selected_lines(h_idx, cx);
                            }))
                            .child(cat_v.t("changes.discard_lines").to_string()),
                    );
            }
            h_acts = h_acts
                .child(
                    div()
                        .id(SharedString::from(format!("stage-hunk-{h_idx}")))
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .bg(accent)
                        .text_color(accent_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.stage_hunk(h_idx, cx)))
                        .child(cat_v.t("changes.stage_hunk").to_string()),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("disc-hunk-{h_idx}")))
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .bg(widget_bg)
                        .text_color(err_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.discard_hunk(h_idx, cx)))
                        .child(cat_v.t("changes.discard_hunk").to_string()),
                );
        } else if is_staged {
            if sel_count > 0 {
                let unstage_lines_txt =
                    format!("{} ({sel_count})", cat_v.t("changes.unstage_lines"));
                h_acts = h_acts.child(
                    div()
                        .id(SharedString::from(format!("unstage-lines-{h_idx}")))
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .bg(accent)
                        .text_color(accent_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.unstage_selected_lines(h_idx, cx);
                        }))
                        .child(unstage_lines_txt),
                );
            }
            h_acts = h_acts.child(
                div()
                    .id(SharedString::from(format!("unstage-hunk-{h_idx}")))
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .bg(widget_bg)
                    .text_color(fg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.unstage_hunk(h_idx, cx)))
                    .child(cat_v.t("changes.unstage_hunk").to_string()),
            );
        }
        hunk_bar = hunk_bar.child(h_acts);
    }

    hunk_bar.into_any_element()
}

pub(crate) fn render_truncated_row(
    idx: usize,
    text: &str,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    div()
        .id(SharedString::from(format!("diff-trunc-{idx}")))
        .h(px(DIFF_HUNK_HEIGHT))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .bg(color_to_hsla(p.status_bar_warning_bg))
        .text_color(color_to_hsla(p.status_bar_warning_fg))
        .text_xs()
        .child(text.to_string())
        .into_any_element()
}

/// Converts a unified diff hunk header (`@@ -102,15 +102,19 @@ fn foo()`) into a clean
/// compact hidden-lines summary (`▲ 101 lines hidden`) plus optional trailing symbol context.
fn format_compact_hunk_label(
    h_idx: usize,
    header: &str,
    cat: &Catalog,
) -> (String, Option<String>) {
    let trimmed = header.trim();
    let Some(rest) = trimmed.strip_prefix("@@") else {
        return (header.to_string(), None);
    };
    let Some((range_part, after)) = rest.split_once("@@") else {
        return (header.to_string(), None);
    };
    let ctx = after.trim();
    let fn_ctx = (!ctx.is_empty()).then(|| ctx.to_string());
    let new_start = range_part
        .split_whitespace()
        .find_map(|tok| tok.strip_prefix('+'))
        .and_then(|s| s.split(',').next())
        .and_then(|n| n.parse::<usize>().ok());

    let label = if h_idx == 0 {
        if let Some(start) = new_start
            && start > 1
        {
            let hidden = (start - 1).to_string();
            format!(
                "▲ {}",
                cat.tf("changes.lines_hidden", &[("count", &hidden)])
            )
        } else {
            format!("@@{}@@", range_part.trim())
        }
    } else {
        format!("▲ {}", range_part.trim())
    };
    (label, fn_ctx)
}
