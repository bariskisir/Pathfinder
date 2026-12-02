use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{AppContext, Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

/// Startup warning modal displayed whenever no usable system `git` executable is found.
pub fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let warn = color_to_hsla(p.warning_fg);
    let box_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);

    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .child(
            div()
                .text_color(warn)
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("git_missing.body")),
        )
        .child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(box_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .text_color(fg)
                .child(t("git_missing.install_win"))
                .child(t("git_missing.install_mac"))
                .child(t("git_missing.install_linux")),
        )
        .child(modal_field(
            t("git_missing.custom_path"),
            &app.modal_input_1,
            muted,
        ))
        .child(
            div()
                .flex()
                .justify_between()
                .gap(px(8.0))
                .child(secondary_btn(
                    "gm-browse",
                    t("common.browse"),
                    p,
                    cx,
                    Box::new(|_, w, cx| {
                        let wh = w.window_handle();
                        cx.spawn(
                            async move |this: gpui_kit::WeakEntity<PathFinderApp>,
                                        cx: &mut gpui_kit::AsyncApp| {
                                let file = cx
                                    .background_executor()
                                    .spawn(async move {
                                        rfd::FileDialog::new()
                                            .set_title("Select Git Executable")
                                            .pick_file()
                                    })
                                    .await;
                                if let Some(f) = file {
                                    let s = f.to_string_lossy().into_owned();
                                    let _ = cx.update_window(wh, |_, window, cx| {
                                        let _ = this.update(cx, |app, cx| {
                                            app.modal_input_1
                                                .update(cx, |inp, cx| inp.set_value(s, window, cx));
                                        });
                                    });
                                }
                            },
                        )
                        .detach();
                    }),
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(secondary_btn(
                            "gm-continue",
                            t("git_missing.continue_anyway"),
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.modal = ActiveModal::None;
                                cx.notify();
                            }),
                        ))
                        .child(primary_btn(
                            "gm-recheck",
                            t("common.recheck"),
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                let raw = a.modal_input_1.read(cx).value().to_string();
                                let custom = (!raw.trim().is_empty()).then(|| PathBuf::from(raw));
                                a.recheck_system_git(custom, cx);
                            }),
                        )),
                ),
        )
        .into_any_element();

    (t("git_missing.title"), 580.0, body)
}
