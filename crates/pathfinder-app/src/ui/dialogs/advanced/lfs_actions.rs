use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind};
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_lfs_action_bar(
    cat: &Catalog,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();

    div()
        .flex()
        .flex_wrap()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .child(secondary_btn(
                    "lfs-pull",
                    t("lfs.pull_btn"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        let busy = a.t("busy.lfs_pull").to_string();
                        let ok = a.t("toast.lfs_pull").to_string();
                        a.run_async_remote_git_op(
                            busy,
                            ok,
                            SshRemoteHint::fetch(None),
                            |repo| repo.lfs_pull(),
                            cx,
                        );
                    }),
                ))
                .child(secondary_btn(
                    "lfs-lock",
                    t("lfs.lock_btn"),
                    p,
                    cx,
                    Box::new(|a, w, cx| {
                        let path = a.modal_input_2.read(cx).value().trim().to_string();
                        if path.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let wh = w.window_handle();
                        let busy = a.t("busy.lfs_lock").to_string();
                        let ok = a.t("toast.lfs_locked").to_string();
                        a.run_async_git_op_with_callback(
                            busy,
                            ok,
                            move |repo| repo.lfs_lock(&path),
                            Some(Box::new(move |app, cx| {
                                app.defer_in_window(
                                    wh,
                                    crate::state::PathFinderApp::open_lfs_manager,
                                    cx,
                                );
                            })),
                            cx,
                        );
                    }),
                ))
                .child(secondary_btn(
                    "lfs-unlock",
                    t("lfs.unlock_btn"),
                    p,
                    cx,
                    Box::new(|a, w, cx| {
                        let path = a.modal_input_2.read(cx).value().trim().to_string();
                        if path.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let wh = w.window_handle();
                        let busy = a.t("busy.lfs_unlock").to_string();
                        let ok = a.t("toast.lfs_unlocked").to_string();
                        a.run_async_git_op_with_callback(
                            busy,
                            ok,
                            move |repo| repo.lfs_unlock(&path, false),
                            Some(Box::new(move |app, cx| {
                                app.defer_in_window(
                                    wh,
                                    crate::state::PathFinderApp::open_lfs_manager,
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
                    "lfs-track",
                    t("lfs.track_btn"),
                    p,
                    cx,
                    Box::new(|a, w, cx| {
                        let pat = a.modal_input_1.read(cx).value().trim().to_string();
                        if pat.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let wh = w.window_handle();
                        let busy = a.t("busy.lfs_track").to_string();
                        let ok = a.t("toast.lfs_tracked").to_string();
                        a.run_async_git_op_with_callback(
                            busy,
                            ok,
                            move |repo| repo.lfs_track(&pat),
                            Some(Box::new(move |app, cx| {
                                app.defer_in_window(
                                    wh,
                                    crate::state::PathFinderApp::open_lfs_manager,
                                    cx,
                                );
                            })),
                            cx,
                        );
                    }),
                )),
        )
}
