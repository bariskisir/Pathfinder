use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConfigEntry;

pub(super) fn render_repo_settings(
    app: &mut PathFinderApp,
    entries: Vec<ConfigEntry>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let mut cfg_list = div()
        .id("rcfg-scroll")
        .max_h(px(190.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(3.0));
    for (i, e) in entries.iter().enumerate() {
        let k_pick = e.key.clone();
        let v_pick = e.value.clone();
        cfg_list = cfg_list.child(
            div()
                .id(SharedString::from(format!("rcfg-row-{i}")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .bg(btn_bg)
                .cursor_pointer()
                .font_family("Consolas")
                .text_xs()
                .flex()
                .justify_between()
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.modal_input_1
                        .update(cx, |s, cx| s.set_value(k_pick.clone(), w, cx));
                    this.modal_input_2
                        .update(cx, |s, cx| s.set_value(v_pick.clone(), w, cx));
                    cx.notify();
                }))
                .child(div().text_color(accent).child(e.key.clone()))
                .child(div().text_color(fg).child(e.value.clone())),
        );
    }
    let presets = [
        "user.name",
        "user.email",
        "pull.rebase",
        "core.autocrlf",
        "commit.gpgsign",
    ];
    let mut preset_row = div().flex().flex_wrap().gap(px(5.0)).text_xs();
    for (i, preset_key) in presets.into_iter().enumerate() {
        let cur_val = entries
            .iter()
            .find(|e| e.key == preset_key)
            .map(|e| e.value.clone())
            .unwrap_or_default();
        preset_row = preset_row.child(
            div()
                .id(SharedString::from(format!("rcfg-pre-{i}")))
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .cursor_pointer()
                .text_color(muted)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.modal_input_1
                        .update(cx, |s, cx| s.set_value(preset_key, w, cx));
                    this.modal_input_2
                        .update(cx, |s, cx| s.set_value(cur_val.clone(), w, cx));
                    cx.notify();
                }))
                .child(preset_key),
        );
    }
    (
        t("dialog.repo_settings_title"),
        580.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(preset_row)
            .child(cfg_list)
            .child(modal_field(
                t("field.config_key"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.config_value"),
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
                        "rcfg-set",
                        t("repo_settings.save_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let k = a.modal_input_1.read(cx).value().trim().to_string();
                            let v = a.modal_input_2.read(cx).value().to_string();
                            if k.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.save_repo_config_async(k, v, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
