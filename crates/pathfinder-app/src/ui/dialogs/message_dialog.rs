use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::{
    ClipboardItem, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub fn render(
    app: &mut PathFinderApp,
    kind: ToastKind,
    message: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let bg = color_to_hsla(p.editor_bg);
    let scroll_handle = app.error_dialog_scroll_handle.clone();

    let title = match kind {
        ToastKind::Error => cat.t("error.dialog_title").to_string(),
        ToastKind::Warning => cat.t("error.warning_dialog_title").to_string(),
        ToastKind::Info | ToastKind::Success => cat.t("error.message_dialog_title").to_string(),
    };

    let mut lines_col = div().w_full().flex_none().flex().flex_col().gap(px(2.0));
    for line in message.lines() {
        let text = if line.is_empty() {
            " ".to_string()
        } else {
            line.to_string()
        };
        lines_col = lines_col.child(div().w_full().min_w_0().child(text));
    }

    let copy_text = message;
    (
        title,
        640.0,
        div()
            .id("message-popup-dialog")
            .debug_selector(|| "message-popup-dialog".to_string())
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .h(px(260.0))
                    .w_full()
                    .rounded(px(4.0))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_row()
                    .child(
                        div()
                            .id("msg-dialog-scroll")
                            .debug_selector(|| "msg-dialog-scroll".to_string())
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(&scroll_handle)
                            .p(px(10.0))
                            .font_family("Consolas")
                            .text_xs()
                            .text_color(fg)
                            .child(lines_col),
                    )
                    .child(
                        div()
                            .id("msg-dialog-scrollbar")
                            .debug_selector(|| "msg-dialog-scrollbar".to_string())
                            .w(px(16.0))
                            .h_full()
                            .flex_shrink_0()
                            .relative()
                            .child(
                                Scrollbar::vertical(&scroll_handle)
                                    .id("msg-dialog-sb")
                                    .viewport_from_layout(),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "msg-dialog-copy",
                        cat.t("common.copy").to_string(),
                        p,
                        cx,
                        Box::new(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                        }),
                    ))
                    .child(primary_btn(
                        "msg-dialog-ok",
                        cat.t("error.ok").to_string(),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}
