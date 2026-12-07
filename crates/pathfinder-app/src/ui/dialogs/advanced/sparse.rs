use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::SparseCheckoutInfo;

pub(super) fn render_sparse_checkout_manager(
    app: &mut PathFinderApp,
    info: SparseCheckoutInfo,
    cone: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    let status_s = if info.enabled {
        t("common.enabled")
    } else {
        t("common.disabled")
    };
    let mode_s = if info.cone_mode { "Cone" } else { "No-Cone" };
    (
        t("dialog.sparse_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .text_xs()
            .child(div().text_color(fg).child(cat.tf(
                "sparse.summary",
                &[("status", status_s.as_str()), ("mode", mode_s)],
            )))
            .child(modal_field(
                t("field.sparse_patterns"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .id("sp-cone")
                    .cursor_pointer()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::SparseCheckoutManager {
                            info: info.clone(),
                            cone: !cone,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if cone { "☑" } else { "☐" },
                        t("sparse.cone_mode")
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(secondary_btn(
                        "sp-disable",
                        t("sparse.disable_btn"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            let wh = w.window_handle();
                            let busy = a.t("busy.sparse_disable").to_string();
                            let ok = a.t("toast.sparse_disabled").to_string();
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                |repo| repo.sparse_checkout_disable(),
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_sparse_checkout_manager,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(secondary_btn(
                                "m-cancel",
                                t("common.close"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(primary_btn(
                                "sp-set",
                                t("sparse.apply_btn"),
                                p,
                                cx,
                                Box::new(move |a, w, cx| {
                                    let raw = a.modal_input_1.read(cx).value().to_string();
                                    let pats: Vec<String> =
                                        raw.split_whitespace().map(ToString::to_string).collect();
                                    if pats.is_empty() {
                                        let msg = a.t("toast.fields_required").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    }
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.sparse_apply").to_string();
                                    let ok = a.t("toast.sparse_applied").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        move |repo| repo.sparse_checkout_set(&pats, cone),
                                        Some(Box::new(move |app, cx| {
                                            app.defer_in_window(
                                                wh,
                                                crate::state::PathFinderApp::open_sparse_checkout_manager,
                                                cx,
                                            );
                                        })),
                                        cx,
                                    );
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
