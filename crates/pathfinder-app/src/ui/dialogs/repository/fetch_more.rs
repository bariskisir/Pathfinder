use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

/// Renders the Fetch More dialog for deepening shallow clones or unshallowing completely.
pub(crate) fn render_fetch_more(
    app: &PathFinderApp,
    remote: String,
    is_shallow: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);

    let r_deepen = remote.clone();
    let r_unshallow = remote.clone();
    let r_depth = remote.clone();

    (
        t("menu.remote.fetch_more"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_xs().text_color(fg).child(format!(
                "{}: {remote} ({})",
                t("field.remote"),
                if is_shallow {
                    t("dialog.fetch_more_shallow")
                } else {
                    t("dialog.fetch_more_full")
                }
            )))
            .child(modal_field(
                t("field.deepen_commits"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .when(is_shallow, |el| {
                                el.child(secondary_btn(
                                    "fm-unshallow",
                                    t("dialog.unshallow_btn"),
                                    p,
                                    cx,
                                    Box::new(move |a, _, cx| {
                                        let r = (!r_unshallow.trim().is_empty())
                                            .then(|| r_unshallow.clone());
                                        a.fetch_unshallow_async(r, cx);
                                    }),
                                ))
                            })
                            .child(secondary_btn(
                                "fm-set-depth",
                                t("menu.remote.set_depth"),
                                p,
                                cx,
                                Box::new(move |a, w, cx| {
                                    a.open_modal_with_defaults(
                                        ActiveModal::SetShallowDepth,
                                        ("Remote", &r_depth),
                                        ("Depth", "50"),
                                        ("", ""),
                                        w,
                                        cx,
                                    );
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(secondary_btn(
                                "fm-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(primary_btn(
                                "fm-deepen",
                                t("dialog.deepen_btn"),
                                p,
                                cx,
                                Box::new(move |a, _, cx| {
                                    let raw = a.modal_input_1.read(cx).value().trim().to_string();
                                    let Some(deepen) = raw.parse::<u32>().ok().filter(|&n| n > 0)
                                    else {
                                        let msg = a.t("toast.invalid_depth").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    };
                                    let r = (!r_deepen.trim().is_empty()).then(|| r_deepen.clone());
                                    a.fetch_deepen_async(r, deepen, cx);
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
