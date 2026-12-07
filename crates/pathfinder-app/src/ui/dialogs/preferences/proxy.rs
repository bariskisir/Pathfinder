//! `Proxy` preferences page (`No Proxy`, `System Proxy`, or manual host/port/username).

use super::controls::pref_radio_row;
use super::controls::pref_section_heading;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use crate::ui::widgets::primary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;
use pathfinder_core::ProxyMode;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let mode = app.settings.proxy.mode;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_proxy"), p))
        .child(pref_radio_row(
            "pr-proxy-none",
            t("prefs.proxy_none"),
            mode == ProxyMode::None,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.proxy.mode = ProxyMode::None;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_radio_row(
            "pr-proxy-sys",
            t("prefs.proxy_system"),
            mode == ProxyMode::System,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.proxy.mode = ProxyMode::System;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_radio_row(
            "pr-proxy-manual",
            t("prefs.proxy_manual"),
            mode == ProxyMode::Manual,
            p,
            cx,
            Box::new(|a, w, cx| {
                a.settings.proxy.mode = ProxyMode::Manual;
                let host = a.settings.proxy.host.clone();
                let port = a.settings.proxy.port.to_string();
                let user = a.settings.proxy.username.clone();
                a.modal_input_1.update(cx, |s, cx| s.set_value(host, w, cx));
                a.modal_input_2.update(cx, |s, cx| s.set_value(port, w, cx));
                a.modal_input_3.update(cx, |s, cx| s.set_value(user, w, cx));
                a.persist_settings();
                cx.notify();
            }),
        ))
        .when(mode == ProxyMode::Manual, |el| {
            el.child(
                div()
                    .pl(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(modal_field(
                        t("prefs.proxy_host"),
                        &app.modal_input_1,
                        muted,
                    ))
                    .child(modal_field(
                        t("prefs.proxy_port"),
                        &app.modal_input_2,
                        muted,
                    ))
                    .child(modal_field(
                        t("prefs.proxy_user"),
                        &app.modal_input_3,
                        muted,
                    ))
                    .child(div().flex().justify_end().child(primary_btn(
                        "pr-proxy-save",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.settings.proxy.host =
                                a.modal_input_1.read(cx).value().trim().to_string();
                            if let Ok(port) = a.modal_input_2.read(cx).value().trim().parse::<u16>()
                            {
                                a.settings.proxy.port = port;
                            }
                            a.settings.proxy.username =
                                a.modal_input_3.read(cx).value().trim().to_string();
                            a.persist_settings();
                            cx.notify();
                        }),
                    ))),
            )
        })
        .into_any_element()
}
