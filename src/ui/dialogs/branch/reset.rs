use crate::foundation::PathFinderPalette;
use crate::git::ResetMode;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, px,
};

pub(super) fn render_reset_to_ref(
    app: &mut PathFinderApp,
    mode: ResetMode,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let rbtn = |m: ResetMode, lbl: String| {
        let on = mode == m;
        div()
            .id(SharedString::from(format!("rm-{m:?}")))
            .debug_selector(move || format!("rm-{m:?}"))
            .px(px(8.0))
            .py(px(3.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on { accent } else { btn_bg })
            .text_color(if on { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| {
                let t = this.modal_input_1.read(cx).value().to_string();
                this.modal = ActiveModal::ResetToRef { target: t, mode: m };
                cx.notify();
            }))
            .child(lbl)
    };
    (
        t("dialog.reset_branch_title"),
        570.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.target_ref"), &app.modal_input_1, muted))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(rbtn(ResetMode::Soft, t("reset.soft")))
                    .child(rbtn(ResetMode::Mixed, t("reset.mixed")))
                    .child(rbtn(ResetMode::Hard, t("reset.hard")))
                    .child(rbtn(ResetMode::Keep, t("reset.keep")))
                    .child(rbtn(ResetMode::Merge, t("reset.merge"))),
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
                        "m-rst-ok",
                        t("log.reset"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let tgt = a.modal_input_1.read(cx).value().trim().to_string();
                            if tgt.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.tf("busy.resetting", &[("target", &tgt)]);
                            let ok = a.tf("toast.reset_to", &[("target", &tgt)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(busy, ok, move |repo| repo.reset(&tgt, mode), cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
