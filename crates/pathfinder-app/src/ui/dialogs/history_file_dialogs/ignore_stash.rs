use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_edit_ignore_file(
    app: &mut PathFinderApp,
    local_exclude: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    (
        t("dialog.edit_ignore_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("eign-repo")
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(3.0))
                            .cursor_pointer()
                            .text_xs()
                            .bg(if !local_exclude { accent } else { btn_bg })
                            .text_color(if !local_exclude { accent_fg } else { muted })
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.open_edit_ignore_file_modal(false, w, cx);
                            }))
                            .child(".gitignore"),
                    )
                    .child(
                        div()
                            .id("eign-local")
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(3.0))
                            .cursor_pointer()
                            .text_xs()
                            .bg(if local_exclude { accent } else { btn_bg })
                            .text_color(if local_exclude { accent_fg } else { muted })
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.open_edit_ignore_file_modal(true, w, cx);
                            }))
                            .child(".git/info/exclude"),
                    ),
            )
            .child(
                div()
                    .h(px(240.0))
                    .child(Textarea::new(&app.code_editor_input).small().h_full()),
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
                    .child(primary_btn(
                        "m-eign-ok",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.save_ignore_file_async(local_exclude, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_rename_stash(
    app: &mut PathFinderApp,
    selector: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let sel = selector.clone();

    (
        cat.tf("dialog.rename_stash_title", &[("selector", &selector)]),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.stash_description"),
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
                        "m-ren-st-ok",
                        t("common.rename"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let msg = a.modal_input_1.read(cx).value().to_string();
                            a.rename_stash_async(sel.clone(), msg, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
