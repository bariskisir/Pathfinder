use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ConfigEntry;

/// Advanced raw `.git/config` key/value viewer and editor tab.
pub(super) fn render_raw_config_tab(
    app: &PathFinderApp,
    entries: &[ConfigEntry],
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let mut cfg_list = div()
        .id("rcfg-scroll")
        .max_h(px(145.0))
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

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(cfg_list)
        .child(modal_field(
            cat.t("field.config_key").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(modal_field(
            cat.t("field.config_value").to_string(),
            &app.modal_input_2,
            muted,
        ))
        .child(div().flex().justify_end().child(primary_btn(
            "rcfg-set",
            cat.t("repo_settings.save_btn").to_string(),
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
        )))
        .into_any_element()
}
