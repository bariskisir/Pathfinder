use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::pane_header_with_slot;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};

/// Bottom Pane: Live Output console recording every executed `git` command.
pub fn render_output_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let title = app.t("pane.output").to_string();
    let clear_lbl = app.t("common.clear").to_string();
    let ready_lbl = app.t("status.output_ready").to_string();
    let bg = color_to_hsla(p.panel_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let entries = app.runner.output_log().entries();

    let clear_btn = div()
        .id("out-clear")
        .cursor_pointer()
        .text_xs()
        .text_color(muted)
        .hover(move |s| s.text_color(fg))
        .on_click(cx.listener(|this, _, _, cx| {
            this.runner.output_log().clear();
            cx.notify();
        }))
        .child(clear_lbl)
        .into_any_element();

    let mut log_list = div()
        .id("output-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .p(px(6.0))
        .font_family("Consolas")
        .text_xs()
        .flex()
        .flex_col()
        .gap(px(4.0));

    if entries.is_empty() {
        log_list = log_list.child(div().text_color(muted).child(ready_lbl));
    } else {
        for e in entries.into_iter().rev() {
            let status_color = if e.success { ok_fg } else { err_fg };
            log_list = log_list.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().text_color(status_color).child(if e.success {
                                "✓"
                            } else {
                                "✕"
                            }))
                            .child(
                                div()
                                    .text_color(fg)
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .child(e.command_display),
                            )
                            .child(
                                div()
                                    .text_color(muted)
                                    .child(format!("({}ms)", e.duration_ms)),
                            ),
                    )
                    .when(!e.stderr.trim().is_empty(), |el| {
                        el.child(div().pl(px(16.0)).text_color(status_color).child(e.stderr))
                    }),
            );
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_t_1()
        .border_color(border)
        .child(pane_header_with_slot(
            format!("{title} ({})", app.runner.output_log().len()),
            &p,
            Some(clear_btn),
        ))
        .child(log_list)
}
