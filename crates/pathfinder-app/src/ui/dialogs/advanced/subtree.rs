use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_subtree_manager(
    app: &mut PathFinderApp,
    squash: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.subtree_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.subtree_prefix"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.subtree_remote"),
                &app.modal_input_2,
                muted,
            ))
            .child(modal_field(
                t("field.subtree_ref"),
                &app.modal_input_3,
                muted,
            ))
            .child(
                div()
                    .id("subt-sq")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::SubtreeManager { squash: !squash };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if squash { "☑" } else { "☐" },
                        t("subtree.squash")
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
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
                    .child(secondary_btn(
                        "subt-pull",
                        t("toolbar.pull"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let pfx = a.modal_input_1.read(cx).value().trim().to_string();
                            let remote_repo = a.modal_input_2.read(cx).value().trim().to_string();
                            let r = a.modal_input_3.read(cx).value().trim().to_string();
                            if pfx.is_empty() || remote_repo.is_empty() || r.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.subtree_pull").to_string();
                            let ok = a.t("toast.subtree_pull").to_string();
                            a.modal = ActiveModal::None;
                            let ssh_remote = Some(remote_repo.clone());
                            a.run_async_remote_git_op(
                                busy,
                                ok,
                                SshRemoteHint::fetch(ssh_remote),
                                move |repo| repo.subtree_pull(&pfx, &remote_repo, &r, squash),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "subt-push",
                        t("toolbar.push"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let pfx = a.modal_input_1.read(cx).value().trim().to_string();
                            let remote_repo = a.modal_input_2.read(cx).value().trim().to_string();
                            let r = a.modal_input_3.read(cx).value().trim().to_string();
                            if pfx.is_empty() || remote_repo.is_empty() || r.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.subtree_push").to_string();
                            let ok = a.t("toast.subtree_push").to_string();
                            a.modal = ActiveModal::None;
                            let ssh_remote = Some(remote_repo.clone());
                            a.run_async_remote_git_op(
                                busy,
                                ok,
                                SshRemoteHint::push(ssh_remote),
                                move |repo| repo.subtree_push(&pfx, &remote_repo, &r),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "subt-split",
                        t("subtree.split_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let pfx = a.modal_input_1.read(cx).value().trim().to_string();
                            let br = a.modal_input_3.read(cx).value().trim().to_string();
                            if pfx.is_empty() || br.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.subtree_split").to_string();
                            let ok = a.t("toast.subtree_split").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.subtree_split(&pfx, &br).map(|_| ()),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "subt-reset",
                        t("subtree.reset_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let pfx = a.modal_input_1.read(cx).value().trim().to_string();
                            let target_ref = a.modal_input_3.read(cx).value().trim().to_string();
                            if pfx.is_empty() || target_ref.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.subtree_reset").to_string();
                            let ok = a.t("toast.subtree_reset").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.subtree_reset(&pfx, &target_ref),
                                cx,
                            );
                        }),
                    ))
                    .child(primary_btn(
                        "subt-add",
                        t("subtree.add_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let pfx = a.modal_input_1.read(cx).value().trim().to_string();
                            let remote_repo = a.modal_input_2.read(cx).value().trim().to_string();
                            let r = a.modal_input_3.read(cx).value().trim().to_string();
                            if pfx.is_empty() || remote_repo.is_empty() || r.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.subtree_add").to_string();
                            let ok = a.t("toast.subtree_add").to_string();
                            a.modal = ActiveModal::None;
                            let ssh_remote = Some(remote_repo.clone());
                            a.run_async_remote_git_op(
                                busy,
                                ok,
                                SshRemoteHint::fetch(ssh_remote),
                                move |repo| repo.subtree_add(&pfx, &remote_repo, &r, squash),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
