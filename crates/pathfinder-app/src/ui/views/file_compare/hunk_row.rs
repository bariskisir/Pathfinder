use crate::state::{DIFF_HUNK_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::DiffScope;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_fc_hunk_row(
    idx: usize,
    h_idx: usize,
    header: &str,
    is_untracked_file: bool,
    scope: &DiffScope,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hunk_bg = color_to_hsla(p.diff_hunk_bg);
    let hunk_fg = color_to_hsla(p.diff_hunk_fg);
    let is_wt = *scope == DiffScope::WorkingTreeVsIndex;
    let is_staged = *scope == DiffScope::IndexVsHead;

    let mut h_acts = div().flex().items_center().gap(px(5.0)).flex_shrink_0();
    if is_untracked_file {
        h_acts = h_acts.child(pill_btn(
            SharedString::from(format!("fc-stage-new-{h_idx}")),
            cat.t("changes.stage_file").to_string(),
            accent,
            accent_fg,
            cx.listener(|this, _, _, cx| this.file_compare_stage_file(cx)),
        ));
    } else if is_wt {
        h_acts = h_acts
            .child(pill_btn(
                SharedString::from(format!("fc-stage-hunk-{h_idx}")),
                cat.t("changes.stage_hunk").to_string(),
                accent,
                accent_fg,
                cx.listener(move |this, _, _, cx| {
                    this.file_compare_stage_hunk(h_idx, cx);
                }),
            ))
            .child(pill_btn(
                SharedString::from(format!("fc-revert-hunk-{h_idx}")),
                cat.t("compare.revert_hunk").to_string(),
                color_to_hsla(p.widget_bg),
                color_to_hsla(p.error_fg),
                cx.listener(move |this, _, _, cx| {
                    this.file_compare_revert_hunk(h_idx, cx);
                }),
            ));
    } else if is_staged {
        h_acts = h_acts.child(pill_btn(
            SharedString::from(format!("fc-unstage-hunk-{h_idx}")),
            cat.t("changes.unstage_hunk").to_string(),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| {
                this.file_compare_unstage_hunk(h_idx, cx);
            }),
        ));
    }

    div()
        .id(SharedString::from(format!("fc-hk-{idx}")))
        .h(px(DIFF_HUNK_HEIGHT))
        .w_full()
        .pl(px(10.0))
        .pr(px(14.0))
        .bg(hunk_bg)
        .border_y_1()
        .border_color(border)
        .font_family("Consolas")
        .text_xs()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(hunk_fg)
                .child(header.to_string()),
        )
        .child(h_acts)
        .into_any_element()
}

pub(super) fn render_fc_info_row(
    idx: usize,
    text: &str,
    is_warning: bool,
    p: &PathFinderPalette,
) -> gpui_kit::AnyElement {
    let bg = if is_warning {
        color_to_hsla(p.status_bar_warning_bg)
    } else {
        color_to_hsla(p.diff_hunk_bg)
    };
    let fg = if is_warning {
        color_to_hsla(p.status_bar_warning_fg)
    } else {
        color_to_hsla(p.diff_hunk_fg)
    };
    div()
        .id(SharedString::from(format!("fc-info-{idx}")))
        .h(px(DIFF_HUNK_HEIGHT))
        .w_full()
        .px(px(12.0))
        .flex()
        .items_center()
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .child(text.to_string())
        .into_any_element()
}
