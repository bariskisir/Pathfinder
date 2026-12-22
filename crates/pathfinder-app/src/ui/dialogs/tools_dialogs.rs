use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    ClipboardItem, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

/// Renders a scrollable monospace diagnostic/tool output dialog with Copy and Close controls.
pub fn render_tool_output(
    app: &PathFinderApp,
    title: String,
    content: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let scroll = app.error_dialog_scroll_handle.clone();
    let copy_text = content.clone();

    (
        title,
        660.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .id("tool-output-scroll")
                    .w_full()
                    .h(px(320.0))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .rounded(px(4.0))
                    .p(px(10.0))
                    .pr(px(14.0))
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(fg)
                    .child(content),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "tool-copy",
                        t("common.copy"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                            let msg = a.t("toast.copied_short").to_string();
                            a.notify_toast(ToastKind::Info, msg, cx);
                        }),
                    ))
                    .child(primary_btn(
                        "tool-close",
                        t("common.close"),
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

/// Renders the Garbage Collection options modal (`--aggressive`, `git prune`).
pub fn render_garbage_collection(
    app: &PathFinderApp,
    aggressive: bool,
    prune_now: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.gc_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_xs().text_color(muted).child(t("dialog.gc_desc")))
            .child(
                div()
                    .id("gc-aggressive")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::GarbageCollection {
                            aggressive: !aggressive,
                            prune_now,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if aggressive { "☑" } else { "☐" },
                        t("menu.tools.gc_aggressive")
                    )),
            )
            .child(
                div()
                    .id("gc-prune")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::GarbageCollection {
                            aggressive,
                            prune_now: !prune_now,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if prune_now { "☑" } else { "☐" },
                        t("dialog.gc_prune_now")
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "gc-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "gc-run",
                        t("menu.tools.gc"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.run_gc_async(aggressive, prune_now, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
