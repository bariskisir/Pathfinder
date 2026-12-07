use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::RerereStatus;

pub(super) fn render_rerere_manager(
    app: &mut PathFinderApp,
    status: RerereStatus,
    diff_preview: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let next_enabled = !status.enabled;
    let en_s = status.enabled.to_string();
    let rec_s = status.recorded_entries.to_string();
    let act_s = status.active_conflicts.len().to_string();
    (
        t("dialog.rerere_title"),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .text_xs()
            .child(div().text_color(fg).child(cat.tf(
                "rerere.summary",
                &[("enabled", &en_s), ("recorded", &rec_s), ("active", &act_s)],
            )))
            .when(!diff_preview.trim().is_empty(), |el| {
                el.child(
                    div()
                        .id("rr-diff")
                        .max_h(px(150.0))
                        .overflow_y_scrollbar()
                        .p(px(6.0))
                        .rounded(px(4.0))
                        .bg(btn_bg)
                        .font_family("Consolas")
                        .text_color(muted)
                        .child(diff_preview),
                )
            })
            .child(modal_field(
                t("field.rerere_forget_path"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(primary_btn(
                                "rr-toggle",
                                if status.enabled {
                                    t("rerere.disable_btn")
                                } else {
                                    t("rerere.enable_btn")
                                },
                                p,
                                cx,
                                Box::new(move |a, w, cx| {
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.rerere_update").to_string();
                                    let ok = a.t("toast.rerere_updated").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        move |repo| repo.rerere_set_enabled(next_enabled),
                                        Some(Box::new(move |app, cx| {
                                            app.defer_in_window(
                                                wh,
                                                crate::state::PathFinderApp::open_rerere_manager,
                                                cx,
                                            );
                                        })),
                                        cx,
                                    );
                                }),
                            ))
                            .child(secondary_btn(
                                "rr-gc",
                                t("rerere.gc_btn"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.rerere_gc").to_string();
                                    let ok = a.t("toast.rerere_gc").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        |repo| repo.rerere_gc(),
                                        Some(Box::new(move |app, cx| {
                                            app.defer_in_window(
                                                wh,
                                                crate::state::PathFinderApp::open_rerere_manager,
                                                cx,
                                            );
                                        })),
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
                                "rr-forget",
                                t("rerere.forget_btn"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let path = a.modal_input_1.read(cx).value().trim().to_string();
                                    if path.is_empty() {
                                        let msg = a.t("toast.fields_required").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    }
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.rerere_forget").to_string();
                                    let ok = a.t("toast.rerere_forgot").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        move |repo| repo.rerere_forget(&path),
                                        Some(Box::new(move |app, cx| {
                                            app.defer_in_window(
                                                wh,
                                                crate::state::PathFinderApp::open_rerere_manager,
                                                cx,
                                            );
                                        })),
                                        cx,
                                    );
                                }),
                            ))
                            .child(secondary_btn(
                                "m-cancel",
                                t("common.close"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
