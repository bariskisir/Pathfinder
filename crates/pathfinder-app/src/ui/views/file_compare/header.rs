use super::FileCompareViewData;
use super::action_bar::render_action_bar;
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, toggle_pill_btn, truncate_header_path};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::DiffScope;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_top_header(
    data: &FileCompareViewData,
    additions: usize,
    deletions: usize,
    total_changes: usize,
    active_change_idx: usize,
    can_edit_right: bool,
    has_unsaved_edits: bool,
    ignore_ws: bool,
    no_changes_lbl: &str,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let scope_badge = format!("{} ↔ {}", data.left_label, data.right_label);
    let short_path = truncate_header_path(&data.path, 64);
    let title_prefix = cat.t("view.file_compare_title").to_string();

    let stage_action_btn = match data.scope {
        DiffScope::IndexVsHead => Some(
            pill_btn(
                "fc-unstage-file".into(),
                cat.t("changes.unstage_file").to_string(),
                widget_bg,
                fg,
                cx.listener(|this, _, _, cx| this.file_compare_unstage_file(cx)),
            )
            .into_any_element(),
        ),
        DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead => Some(
            pill_btn(
                "fc-stage-file".into(),
                cat.t("changes.stage_file").to_string(),
                accent,
                accent_fg,
                cx.listener(|this, _, _, cx| this.file_compare_stage_file(cx)),
            )
            .into_any_element(),
        ),
        DiffScope::Commit(_) | DiffScope::Range { .. } => None,
    };

    let edit_lbl = if data.editing_right {
        cat.t("compare.btn").to_string()
    } else {
        cat.t("compare.edit_right").to_string()
    };
    let save_lbl = if has_unsaved_edits {
        format!("• {}", cat.t("common.save"))
    } else {
        cat.t("common.save").to_string()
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
                        .bg(widget_bg)
                        .text_xs()
                        .text_color(muted)
                        .whitespace_nowrap()
                        .child(scope_badge),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_xs()
                        .whitespace_nowrap()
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
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(6.0))
                .when(can_edit_right && data.editing_right, |el| {
                    el.child(pill_btn(
                        "fc-save-right".into(),
                        save_lbl.clone(),
                        accent,
                        accent_fg,
                        cx.listener(|this, _, _, cx| this.save_file_compare_right(cx)),
                    ))
                })
                .when(can_edit_right, |el| {
                    el.child(toggle_pill_btn(
                        "fc-toggle-edit".into(),
                        edit_lbl.clone(),
                        data.editing_right,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.toggle_file_compare_edit_right(window, cx);
                        }),
                    ))
                })
                .when_some(stage_action_btn, |el, btn| el.child(btn))
                .child(pill_btn(
                    "fc-close".into(),
                    cat.t("common.close").to_string(),
                    widget_bg,
                    muted,
                    cx.listener(|this, _, _, cx| this.close_special_view(cx)),
                )),
        );

    let action_bar = render_action_bar(
        total_changes,
        active_change_idx,
        data.compact,
        data.word_wrap,
        ignore_ws,
        no_changes_lbl,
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
