use super::action_bar::render_action_bar;
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, truncate_header_path};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_top_header(
    doc_path: &str,
    total_conflicts: usize,
    unresolved: usize,
    active_conflict_idx: usize,
    word_wrap: bool,
    manual_edit: bool,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let title_prefix = cat.t("view.conflict_title").to_string();
    let short_path = truncate_header_path(doc_path, 64);
    let unresolved_s = unresolved.to_string();
    let status_badge_txt = if unresolved > 0 {
        cat.tf("conflict.unresolved_count", &[("count", &unresolved_s)])
    } else {
        format!("✓ {}", cat.t("conflict.all_resolved"))
    };

    let title_bar = div()
        .h(px(32.0))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(sidebar_bg)
        .border_b_1()
        .border_color(border)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .overflow_hidden()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.tab_active_fg))
                        .whitespace_nowrap()
                        .child(format!("{title_prefix} — {short_path}")),
                )
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(if unresolved > 0 {
                            color_to_hsla(p.diff_removed_line_bg)
                        } else {
                            color_to_hsla(p.diff_inserted_line_bg)
                        })
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(if unresolved > 0 {
                            color_to_hsla(p.git_conflict)
                        } else {
                            color_to_hsla(p.git_added)
                        })
                        .whitespace_nowrap()
                        .child(status_badge_txt),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(6.0))
                .child(pill_btn(
                    "cs-save-resolved".into(),
                    cat.t("conflict.save_resolved").to_string(),
                    accent,
                    accent_fg,
                    cx.listener(|this, _, _, cx| this.save_conflict_solver(true, cx)),
                ))
                .child(pill_btn(
                    "cs-close".into(),
                    cat.t("common.close").to_string(),
                    widget_bg,
                    muted,
                    cx.listener(|this, _, _, cx| this.close_special_view(cx)),
                )),
        );

    let action_bar = render_action_bar(
        total_conflicts,
        active_conflict_idx,
        word_wrap,
        manual_edit,
        hovered,
        p,
        cat,
        cx,
    );

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(title_bar)
        .child(action_bar)
}
