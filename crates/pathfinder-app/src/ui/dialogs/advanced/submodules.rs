use crate::state::{ActiveModal, AsyncSuccessCallback, PathFinderApp, SshRemoteHint, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    AnyWindowHandle, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

fn reload_submodules_cb(wh: AnyWindowHandle) -> Option<AsyncSuccessCallback> {
    Some(Box::new(move |app, cx| {
        app.defer_in_window(wh, crate::state::PathFinderApp::open_submodules_modal, cx);
    }))
}

pub(super) fn render_submodules_manager(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let subs = app
        .active_tab()
        .map(|t| t.submodules.clone())
        .unwrap_or_default();
    let deinit_lbl = t("submodules.deinit");
    let mut slist = div().flex().flex_col().gap(px(4.0));
    for (i, s) in subs.into_iter().enumerate() {
        let sp = s.path.clone();
        slist = slist.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(format!(
                    "{} ({}) [{:?}]",
                    s.path,
                    pathfinder_core::truncate_chars(&s.commit_hash, 7),
                    s.status
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("sub-deinit-{i}")))
                        .cursor_pointer()
                        .text_color(err_fg)
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let p = sp.clone();
                            let wh = w.window_handle();
                            let busy = this.t("busy.deinit_submodule").to_string();
                            let ok = this.t("toast.deinit_submodule").to_string();
                            this.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| repo.deinit_submodule(&p, true),
                                reload_submodules_cb(wh),
                                cx,
                            );
                        }))
                        .child(deinit_lbl.clone()),
                ),
        );
    }
    (
        t("dialog.submodules_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(slist)
            .child(modal_field(
                t("field.submodule_url"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.submodule_path"),
                &app.modal_input_2,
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
                            .child(secondary_btn(
                                "sub-upd",
                                t("submodules.update_init"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.updating_submodules").to_string();
                                    let ok = a.t("toast.updated_submodules").to_string();
                                    a.run_async_remote_git_op_with_callback(
                                        busy,
                                        ok,
                                        SshRemoteHint::fetch(None),
                                        |repo| repo.update_submodules(true, true),
                                        reload_submodules_cb(wh),
                                        cx,
                                    );
                                }),
                            ))
                            .child(secondary_btn(
                                "sub-sync",
                                t("submodules.sync"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.syncing_submodules").to_string();
                                    let ok = a.t("toast.synced_submodules").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        |repo| repo.sync_submodules(true),
                                        reload_submodules_cb(wh),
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
                                "sub-add",
                                t("submodules.add_btn"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let url = a.modal_input_1.read(cx).value().trim().to_string();
                                    let path = a.modal_input_2.read(cx).value().trim().to_string();
                                    if url.is_empty() || path.is_empty() {
                                        let msg = a.t("toast.fields_required").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    }
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.adding_submodule").to_string();
                                    let ok = a.t("toast.added_submodule").to_string();
                                    let ssh_url = Some(url.clone());
                                    a.run_async_remote_git_op_with_callback(
                                        busy,
                                        ok,
                                        SshRemoteHint::fetch(ssh_url),
                                        move |repo| repo.add_submodule(&url, &path),
                                        reload_submodules_cb(wh),
                                        cx,
                                    );
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
