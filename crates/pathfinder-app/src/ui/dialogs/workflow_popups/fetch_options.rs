use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    all_remotes: bool,
    prune: bool,
    tags: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.fetch_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .id("ft-all")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::FetchOptions {
                            all_remotes: !all_remotes,
                            prune,
                            tags,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if all_remotes { "☑" } else { "☐" },
                        t("fetch.all_remotes")
                    )),
            )
            .when(!all_remotes, |el| {
                el.child(modal_field(
                    t("field.remote_name"),
                    &app.modal_input_1,
                    muted,
                ))
            })
            .child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("ft-prune")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::FetchOptions {
                                    all_remotes,
                                    prune: !prune,
                                    tags,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if prune { "☑" } else { "☐" },
                                t("fetch.prune_deleted")
                            )),
                    )
                    .child(
                        div()
                            .id("ft-tags")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::FetchOptions {
                                    all_remotes,
                                    prune,
                                    tags: !tags,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if tags { "☑" } else { "☐" },
                                t("fetch.fetch_tags")
                            )),
                    ),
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
                        "m-fetch-ok",
                        t("toolbar.fetch"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let rem = if all_remotes {
                                None
                            } else {
                                let v = a.modal_input_1.read(cx).value().trim().to_string();
                                (!v.is_empty()).then_some(v)
                            };
                            a.modal = ActiveModal::None;
                            a.fetch_with_options(rem, all_remotes, prune, tags, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
