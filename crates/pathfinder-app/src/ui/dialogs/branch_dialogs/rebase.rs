use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::RebaseOptions;

pub(super) fn render_rebase_branch(
    app: &mut PathFinderApp,
    autostash: bool,
    rebase_merges: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.rebase_branch_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.onto_ref"), &app.modal_input_1, muted))
            .child(modal_field(
                t("field.upstream_limit_opt"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("rb-autostash")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::RebaseBranch {
                                    autostash: !autostash,
                                    rebase_merges,
                                };
                                cx.notify();
                            }))
                            .child(format!("{} --autostash", if autostash { "☑" } else { "☐" })),
                    )
                    .child(
                        div()
                            .id("rb-merges")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::RebaseBranch {
                                    autostash,
                                    rebase_merges: !rebase_merges,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} --rebase-merges",
                                if rebase_merges { "☑" } else { "☐" }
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
                        "m-rebase-ok",
                        t("toolbar.rebase"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let onto = a.modal_input_1.read(cx).value().trim().to_string();
                            if onto.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let up = a.modal_input_2.read(cx).value().trim().to_string();
                            let busy = a.tf("busy.rebasing", &[("target", &onto)]);
                            let ok = a.tf("toast.rebased", &[("target", &onto)]);
                            let opts = RebaseOptions {
                                onto,
                                upstream: (!up.is_empty()).then_some(up),
                                autostash,
                                rebase_merges,
                            };
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.rebase_with_options(&opts),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
