use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::MergeMode;

pub(super) fn render_merge_branch(
    app: &mut PathFinderApp,
    mode: MergeMode,
    no_commit: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let mode_btn = |m: MergeMode, lbl: String| {
        let on = mode == m;
        div()
            .id(SharedString::from(format!("mm-{:?}", m)))
            .px(px(8.0))
            .py(px(3.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on { accent } else { btn_bg })
            .text_color(if on { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.modal = ActiveModal::MergeBranch { mode: m, no_commit };
                cx.notify();
            }))
            .child(lbl)
    };
    (
        t("dialog.merge_branch_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.source_branch"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(5.0))
                    .child(mode_btn(MergeMode::Default, t("common.default")))
                    .child(mode_btn(MergeMode::FastForwardOnly, "--ff-only".into()))
                    .child(mode_btn(MergeMode::NoFastForward, "--no-ff".into()))
                    .child(mode_btn(MergeMode::Squash, "--squash".into())),
            )
            .child(
                div()
                    .id("mm-nocommit")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::MergeBranch {
                            mode,
                            no_commit: !no_commit,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if no_commit { "☑" } else { "☐" },
                        t("merge.no_commit")
                    )),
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
                        "m-merge-ok",
                        t("toolbar.merge"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let src = a.modal_input_1.read(cx).value().trim().to_string();
                            if src.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.tf("busy.merging", &[("target", &src)]);
                            let ok = a.tf("toast.merged", &[("target", &src)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.merge(&src, mode, no_commit),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
