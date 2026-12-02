use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_path_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_scan_repos(
    app: &mut PathFinderApp,
    found: Vec<PathBuf>,
    selected: Vec<bool>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let checked_count = selected.iter().filter(|&&b| b).count();
    let count_s = checked_count.to_string();
    let mut list = div()
        .id("scan-repos-list")
        .max_h(px(230.0))
        .overflow_y_scrollbar()
        .p(px(6.0))
        .rounded(px(4.0))
        .bg(btn_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(3.0));
    if found.is_empty() {
        list = list.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("scan_repos.empty_hint")),
        );
    } else {
        for (i, path) in found.iter().enumerate() {
            let is_on = selected.get(i).copied().unwrap_or(false);
            let display = path.display().to_string();
            list = list.child(
                div()
                    .id(SharedString::from(format!("scan-r-{i}")))
                    .px(px(6.0))
                    .py(px(3.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_xs()
                    .font_family("Consolas")
                    .text_color(if is_on { fg } else { muted })
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let ActiveModal::ScanRepos { selected, .. } = &mut this.modal
                            && let Some(slot) = selected.get_mut(i)
                        {
                            *slot = !*slot;
                        }
                        cx.notify();
                    }))
                    .child(format!("{}  {display}", if is_on { "☑" } else { "☐" })),
            );
        }
    }
    (
        t("dialog.scan_repos_title"),
        580.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_path_field(
                t("field.dir_path"),
                &app.modal_input_1,
                "scan-browse-dir",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    a.pick_folder_into_input(inp, "field.dir_path", false, w, cx);
                }),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(secondary_btn(
                        "scan-run-btn",
                        t("scan_repos.scan_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            a.scan_repos_in_dir_async(PathBuf::from(raw), cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .text_xs()
                            .child(
                                div()
                                    .id("scan-sel-all")
                                    .cursor_pointer()
                                    .text_color(accent)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let ActiveModal::ScanRepos { selected, .. } =
                                            &mut this.modal
                                        {
                                            selected.fill(true);
                                        }
                                        cx.notify();
                                    }))
                                    .child(t("common.select_all")),
                            )
                            .child(
                                div()
                                    .id("scan-desel-all")
                                    .cursor_pointer()
                                    .text_color(muted)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let ActiveModal::ScanRepos { selected, .. } =
                                            &mut this.modal
                                        {
                                            selected.fill(false);
                                        }
                                        cx.notify();
                                    }))
                                    .child(t("common.deselect_all")),
                            ),
                    ),
            )
            .child(list)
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
                        "scan-add-btn",
                        cat.tf("scan_repos.add_btn", &[("count", &count_s)]),
                        p,
                        cx,
                        Box::new(|a, _, cx| a.add_scanned_repos(cx)),
                    )),
            )
            .into_any_element(),
    )
}
