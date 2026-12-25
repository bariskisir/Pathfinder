use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};

fn build_notification_bar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
    floating: bool,
) -> Option<impl IntoElement + use<>> {
    let vw = f32::from(window.viewport_size().width);
    if vw > 0.0 {
        app.last_viewport_width = vw;
    }

    let p = app.palette.clone();
    let busy = app.busy_label.clone();
    let toast = app.toast.clone();

    if busy.is_none() && toast.is_none() {
        return None;
    }

    let border = color_to_hsla(p.border);
    let details_lbl = app.t("status.details").to_string();

    let (bg, fg, text, popup_payload, show_details_btn) = if let Some(label) = busy {
        let count_suffix = if app.active_jobs > 1 {
            let cnt = app.active_jobs.to_string();
            format!(" ({})", app.tf("banner.active_tasks", &[("count", &cnt)]))
        } else {
            String::new()
        };
        (color_to_hsla(p.widget_bg), color_to_hsla(p.info_fg), format!("⟳ {label}{count_suffix}"), None, false)
    } else {
        let t = toast?;
        let (bg, fg, icon) = match t.kind {
            ToastKind::Info => (color_to_hsla(p.widget_bg), color_to_hsla(p.editor_fg), "ℹ"),
            ToastKind::Success => (color_to_hsla(p.diff_inserted_line_bg), color_to_hsla(p.git_added), "✓"),
            ToastKind::Warning => {
                (color_to_hsla(p.status_bar_warning_bg), color_to_hsla(p.status_bar_warning_fg), "⚠")
            }
            ToastKind::Error => (color_to_hsla(p.diff_removed_line_bg), color_to_hsla(p.error_fg), "✕"),
        };
        let overflows = app.toast_exceeds_single_line(&t.text);
        let first_line =
            t.text.lines().find(|l| !l.trim().is_empty()).unwrap_or(t.text.as_str()).trim_end_matches('\r');
        let preview = if t.text.contains('\n') || t.text.contains('\r') {
            format!("{icon} {first_line} …")
        } else {
            format!("{icon} {first_line}")
        };
        (bg, fg, preview, Some((t.kind, t.text)), overflows)
    };

    let is_toast = popup_payload.is_some();
    let click_payload = popup_payload.clone();
    let details_payload = popup_payload;

    let base = div()
        .id("bottom-notification-bar")
        .debug_selector(|| "bottom-notification-bar".to_string())
        .when(floating, |el| {
            el.absolute().bottom_0().left_0().right_0().h(px(24.0)).border_t_1().border_color(border).shadow_md()
        })
        .when(!floating, Styled::size_full)
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(bg)
        .text_xs()
        .text_color(fg)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .id("bottom-notification-text")
                .debug_selector(|| "bottom-notification-text".to_string())
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .when_some(click_payload, |el, (kind, full_text)| {
                    el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                        this.open_message_dialog(kind, full_text.clone(), cx);
                    }))
                })
                .child(text),
        )
        .when(show_details_btn, |el| {
            el.when_some(details_payload, |el, (kind, full_text)| {
                el.child(
                    div()
                        .id("bottom-notification-details")
                        .debug_selector(|| "bottom-notification-details".to_string())
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .border_1()
                        .border_color(border)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_message_dialog(kind, full_text.clone(), cx);
                        }))
                        .child(details_lbl.clone()),
                )
            })
        })
        .child(
            div()
                .id("toast-dismiss")
                .debug_selector(|| "toast-dismiss".to_string())
                .px(px(6.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_toast {
                        this.clear_toast(cx);
                    } else {
                        this.busy_label = None;
                        cx.notify();
                    }
                }))
                .child("✕"),
        );

    Some(base)
}

pub fn render_bottom_notification_bar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<impl IntoElement + use<>> {
    build_notification_bar(app, window, cx, true)
}

pub fn render_reserved_bottom_notification_slot(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let bar = build_notification_bar(app, window, cx, false);
    div()
        .id("rb-notification-slot")
        .debug_selector(|| "rb-notification-slot".to_string())
        .w_full()
        .h(px(28.0))
        .flex_shrink_0()
        .bg(color_to_hsla(p.sidebar_bg))
        .border_t_1()
        .border_color(color_to_hsla(p.border))
        .when_some(bar, ParentElement::child)
}
