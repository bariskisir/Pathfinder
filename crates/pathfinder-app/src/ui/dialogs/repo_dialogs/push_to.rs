use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::PushOptions;

pub(super) fn render_push_to(
    app: &mut PathFinderApp,
    force_with_lease: bool,
    force: bool,
    push_tags: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.push_to_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.remote"), &app.modal_input_1, muted))
            .child(modal_field(
                t("field.branch_refspec"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("pt-fwl")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::PushTo {
                                    force_with_lease: !force_with_lease,
                                    force: false,
                                    push_tags,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if force_with_lease { "☑" } else { "☐" },
                                t("push.force_with_lease")
                            )),
                    )
                    .child(
                        div()
                            .id("pt-force")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::PushTo {
                                    force_with_lease: false,
                                    force: !force,
                                    push_tags,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if force { "☑" } else { "☐" },
                                t("push.force")
                            )),
                    )
                    .child(
                        div()
                            .id("pt-tags")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::PushTo {
                                    force_with_lease,
                                    force,
                                    push_tags: !push_tags,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if push_tags { "☑" } else { "☐" },
                                t("push.push_tags")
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
                        "m-pt-ok",
                        t("toolbar.push"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let remote = a.modal_input_1.read(cx).value().trim().to_string();
                            let refspec = a.modal_input_2.read(cx).value().trim().to_string();
                            if remote.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.modal = ActiveModal::None;
                            let opts = PushOptions {
                                remote: Some(remote),
                                refspec: (!refspec.is_empty()).then_some(refspec),
                                set_upstream: true,
                                force_with_lease,
                                force,
                                push_tags,
                            };
                            let busy = a.t("busy.pushing").to_string();
                            let ok = a.t("toast.pushed").to_string();
                            a.run_async_git_op(busy, ok, move |repo| repo.push(&opts), cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
