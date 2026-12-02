use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, px,
};
use pathfinder_core::{Catalog, PathFinderPalette, is_image_path};
use pathfinder_git::FileDiff;
use std::path::{Path, PathBuf};

pub(super) fn render_binary_preview(
    fd: &FileDiff,
    repo_root: Option<&Path>,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let disp = fd.display_path();

    if is_image_path(disp)
        && let Some(root) = repo_root
    {
        let full: PathBuf = root.join(disp);
        if full.is_file() {
            let bytes = std::fs::metadata(&full).map(|m| m.len()).unwrap_or(0);
            let size_txt = format!("{:.1} KiB", (bytes as f64) / 1024.0);
            return div()
                .id("diff-image-scroll")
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
                        .bg(color_to_hsla(p.sidebar_bg))
                        .border_1()
                        .border_color(border)
                        .child(
                            img(full)
                                .max_w(px(520.0))
                                .max_h(px(300.0))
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
        .font_family("Consolas")
        .text_xs()
        .p(px(16.0))
        .text_color(muted)
        .child(format!("{} {}", cat.t("changes.binary"), disp))
        .into_any_element()
}
