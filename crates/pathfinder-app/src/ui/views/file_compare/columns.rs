use super::FileCompareViewData;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::OVERVIEW_RULER_WIDTH;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette, is_image_path};
use std::path::PathBuf;

pub(super) fn render_col_headers(
    data: &FileCompareViewData,
    is_binary: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);

    div()
        .h(px(26.0))
        .w_full()
        .when(!is_binary, |el| el.pr(px(OVERVIEW_RULER_WIDTH)))
        .flex()
        .items_center()
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .child(
            div()
                .w_1_2()
                .min_w(px(0.0))
                .h_full()
                .px(px(10.0))
                .border_r_1()
                .border_color(border)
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
                        .bg(color_to_hsla(p.gutter_deleted)),
                )
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .whitespace_nowrap()
                        .child(format!(
                            "{} ({})",
                            cat.t("compare.old_pane"),
                            data.left_label
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(muted)
                        .child(data.path.clone()),
                ),
        )
        .child(
            div()
                .w_1_2()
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
                        .bg(color_to_hsla(p.gutter_added)),
                )
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .whitespace_nowrap()
                        .child(format!(
                            "{} ({})",
                            cat.t("compare.new_pane"),
                            data.right_label
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(muted)
                        .child(data.path.clone()),
                ),
        )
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
