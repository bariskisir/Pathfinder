use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};

/// Bottom notification and background-activity strip rendered directly above
/// the bottom status bar so operation results and async progress never push
/// down the workspace panes.
pub fn render_bottom_notification_bar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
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
        (
            color_to_hsla(p.widget_bg),
            color_to_hsla(p.info_fg),
            format!("⟳ {label}{count_suffix}"),
            None,
            false,
        )
    } else {
        let t = toast?;
        let (bg, fg, icon) = match t.kind {
            ToastKind::Info => (color_to_hsla(p.widget_bg), color_to_hsla(p.editor_fg), "ℹ"),
            ToastKind::Success => (
                color_to_hsla(p.diff_inserted_line_bg),
                color_to_hsla(p.git_added),
                "✓",
            ),
            ToastKind::Warning => (
                color_to_hsla(p.status_bar_warning_bg),
                color_to_hsla(p.status_bar_warning_fg),
                "⚠",
            ),
            ToastKind::Error => (
                color_to_hsla(p.diff_removed_line_bg),
                color_to_hsla(p.error_fg),
                "✕",
            ),
        };
        let overflows = app.toast_exceeds_single_line(&t.text);
        let first_line = t
            .text
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or(t.text.as_str())
            .trim_end_matches('\r');
        let preview = if t.text.contains('\n') || t.text.contains('\r') {
            format!("{icon} {first_line} …")
        } else {
            format!("{icon} {first_line}")
        };
        (bg, fg, preview, Some((t.kind, t.text)), overflows)
    };

    let show_dismiss = popup_payload.is_some();
    let click_payload = popup_payload.clone();
    let details_payload = popup_payload;

    Some(
        div()
            .id("bottom-notification-bar")
            .debug_selector(|| "bottom-notification-bar".to_string())
            .w_full()
            .h(px(24.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .bg(bg)
            .border_t_1()
            .border_color(border)
            .text_xs()
            .text_color(fg)
            .child(
                div()
                    .id("bottom-notification-text")
                    .debug_selector(|| "bottom-notification-text".to_string())
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when_some(click_payload, |el, (kind, full_text)| {
                        el.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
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
            .when(show_dismiss, |el| {
                el.child(
                    div()
                        .id("toast-dismiss")
                        .px(px(6.0))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.clear_toast(cx)))
                        .child("✕"),
                )
            }),
    )
}
