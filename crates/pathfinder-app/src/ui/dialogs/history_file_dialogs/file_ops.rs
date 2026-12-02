use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_rename_file(
    app: &mut PathFinderApp,
    path: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let old = path.clone();

    (
        cat.tf("dialog.rename_file_title", &[("path", &path)]),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.new_file_path"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-ren-file-ok",
                        t("common.rename"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let new_p = a.modal_input_1.read(cx).value().to_string();
                            a.rename_file_async(old.clone(), new_p, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_delete_file_confirm(
    app: &mut PathFinderApp,
    paths: Vec<String>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let count_s = paths.len().to_string();
    let paths_ok = paths.clone();

    (
        t("dialog.delete_file_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(fg)
                    .child(cat.tf("confirm.delete_files", &[("count", &count_s)])),
            )
            .child(
                div()
                    .id("del-files-list")
                    .max_h(px(160.0))
                    .overflow_y_scrollbar()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(muted)
                    .child(paths.join("\n")),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(danger_btn(
                        "m-del-file-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.execute_delete_files(paths_ok.clone(), cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
