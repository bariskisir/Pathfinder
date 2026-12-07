use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::GitHookInfo;

pub(super) fn render_hooks_manager(
    app: &mut PathFinderApp,
    hooks: Vec<GitHookInfo>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);
    let ok_fg = color_to_hsla(p.git_added);

    let en_lbl = t("common.enabled");
    let dis_lbl = t("hooks.disabled_sample");
    let enable_btn = t("common.enable");
    let disable_btn = t("common.disable");
    let mut hlist = div()
        .id("hooks-scroll")
        .max_h(px(190.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(4.0));
    for (i, h) in hooks.into_iter().enumerate() {
        let hname = h.name.clone();
        let next_on = !h.enabled;
        hlist = hlist.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .flex()
                .justify_between()
                .text_xs()
                .child(format!(
                    "{} ({})",
                    h.name,
                    if h.enabled { &en_lbl } else { &dis_lbl }
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("hk-tog-{i}")))
                        .cursor_pointer()
                        .text_color(if h.enabled { err_fg } else { ok_fg })
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let hn = hname.clone();
                            let wh = w.window_handle();
                            let busy = this.t("busy.toggling_hook").to_string();
                            let ok = this.t("toast.toggled_hook").to_string();
                            this.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| repo.toggle_hook(&hn, next_on),
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_hooks_manager,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }))
                        .child(if h.enabled {
                            disable_btn.clone()
                        } else {
                            enable_btn.clone()
                        }),
                ),
        );
    }
    (
        t("dialog.hooks_title"),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(hlist)
            .child(modal_field(t("field.hook_name"), &app.modal_input_1, muted))
            .child(modal_field(
                t("field.hook_script"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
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
                        "hk-save",
                        t("hooks.create_btn"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            let name = a.modal_input_1.read(cx).value().trim().to_string();
                            let script = a.modal_input_2.read(cx).value().to_string();
                            if name.is_empty() || script.trim().is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let wh = w.window_handle();
                            let busy = a.t("busy.saving_hook").to_string();
                            let ok = a.t("toast.saved_hook").to_string();
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| repo.write_hook(&name, &script, true).map(|_| ()),
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_hooks_manager,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
