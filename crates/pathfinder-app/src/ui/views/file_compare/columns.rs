use super::FileCompareViewData;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use crate::ui::views::overview_ruler::OVERVIEW_RULER_WIDTH;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette, is_image_path};
use std::path::PathBuf;

fn fc_pane_hdr(
    dot: Hsla,
    title: String,
    path: String,
    badge: Option<gpui_kit::AnyElement>,
    fg: Hsla,
    muted: Hsla,
) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .bg(dot),
        )
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .whitespace_nowrap()
                .child(title),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(muted)
                .child(path),
        )
        .when_some(badge, |el, b| el.child(b))
}

pub(super) fn render_col_headers(
    data: &FileCompareViewData,
    is_binary: bool,
    can_edit_right: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let badge = can_edit_right.then(|| {
        let (bg_b, fg_b) = if data.editing_right {
            (
                color_to_hsla(p.accent_blue),
                color_to_hsla(p.accent_blue_fg),
            )
        } else {
            let mut soft = color_to_hsla(p.accent_blue);
            soft.a = 0.20;
            (soft, color_to_hsla(p.accent_blue))
        };
        div()
            .id("fc-editable-badge")
            .debug_selector(|| "fc-editable-badge".to_string())
            .px(px(6.0))
            .py(px(1.5))
            .rounded(px(3.0))
            .bg(bg_b)
            .text_color(fg_b)
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, window, cx| {
                this.start_file_compare_edit_at_line(None, window, cx);
            }))
            .child(cat.t("compare.editable_badge").to_string())
            .into_any_element()
    });

    div()
        .h(px(26.0))
        .w_full()
        .when(!is_binary && !data.editing_right, |el| {
            el.pr(px(OVERVIEW_RULER_WIDTH))
        })
        .flex()
        .items_center()
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .child(fc_pane_hdr(
            color_to_hsla(p.gutter_deleted),
            format!("{} ({})", cat.t("compare.old_pane"), data.left_label),
            data.path.clone(),
            None,
            fg,
            muted,
        ))
        .child(
            div()
                .w(px(DIFF_GUTTER_WIDTH))
                .h_full()
                .flex_shrink_0()
                .border_x_1()
                .border_color(border)
                .bg(panel_bg),
        )
        .child(fc_pane_hdr(
            color_to_hsla(p.gutter_added),
            format!("{} ({})", cat.t("compare.new_pane"), data.right_label),
            data.path.clone(),
            badge,
            fg,
            muted,
        ))
}

pub(super) fn render_binary_body(
    disp: &str,
    repo_root: Option<PathBuf>,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);

    if is_image_path(disp)
        && let Some(root) = repo_root
    {
        let full = root.join(disp);
        if full.is_file() {
            let bytes = std::fs::metadata(&full).map(|m| m.len()).unwrap_or(0);
            let size_txt = format!("{:.1} KiB", (bytes as f64) / 1024.0);
            return div()
                .id("fc-image-scroll")
                .flex_1()
                .w_full()
                .overflow_y_scrollbar()
                .bg(bg)
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(div().text_xs().text_color(muted).child(format!(
                    "{} · {} ({size_txt})",
                    cat.t("changes.image_preview"),
                    disp
                )))
                .child(
                    div()
                        .p(px(8.0))
                        .rounded(px(6.0))
                        .bg(sidebar_bg)
                        .border_1()
                        .border_color(border)
                        .child(
                            img(full)
                                .max_w(px(680.0))
                                .max_h(px(420.0))
                                .object_fit(ObjectFit::Contain),
                        ),
                )
                .into_any_element();
        }
    }

    div()
        .flex_1()
        .w_full()
        .bg(bg)
        .p(px(16.0))
        .text_xs()
        .text_color(muted)
        .child(format!("{} {}", cat.t("changes.binary"), disp))
        .into_any_element()
}
