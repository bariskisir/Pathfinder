use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{ExternalTool, PathFinderPalette};

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let rm_lbl = t("common.remove");
    let mut list = div()
        .id("pr-tools-list")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(5.0));
    for (idx, tool) in app.settings.external_tools.clone().into_iter().enumerate() {
        list = list.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(sidebar_bg)
                .border_1()
                .border_color(border)
                .flex()
                .justify_between()
                .text_xs()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(tool.name),
                        )
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_color(muted)
                                .child(format!("{} {}", tool.command, tool.arguments.join(" "))),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("ext-rm-{idx}")))
                        .cursor_pointer()
                        .text_color(err_fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if idx < this.settings.external_tools.len() {
                                this.settings.external_tools.remove(idx);
                                this.persist_settings();
                                cx.notify();
                            }
                        }))
                        .child(rm_lbl.clone()),
                ),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(list)
        .child(modal_field(t("field.tool_name"), &app.modal_input_1, muted))
        .child(modal_field(
            t("field.tool_command"),
            &app.modal_input_2,
            muted,
        ))
        .child(modal_field(t("field.tool_args"), &app.modal_input_3, muted))
        .child(primary_btn(
            "ext-add-btn",
            t("prefs.add_external_tool"),
            p,
            cx,
            Box::new(|a, w, cx| {
                let name = a.modal_input_1.read(cx).value().trim().to_string();
                let cmd = a.modal_input_2.read(cx).value().trim().to_string();
                let args_raw = a.modal_input_3.read(cx).value().to_string();
                if name.is_empty() || cmd.is_empty() {
                    let msg = a.t("toast.fields_required").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                    return;
                }
                a.settings.external_tools.push(ExternalTool {
                    name,
                    command: cmd,
                    arguments: args_raw
                        .split_whitespace()
                        .map(ToString::to_string)
                        .collect(),
                    working_dir_template: "${repoPath}".to_string(),
                });
                a.persist_settings();
                a.modal_input_1.update(cx, |s, cx| s.set_value("", w, cx));
                a.modal_input_2.update(cx, |s, cx| s.set_value("", w, cx));
                a.modal_input_3.update(cx, |s, cx| s.set_value("", w, cx));
                cx.notify();
            }),
        ))
        .into_any_element()
}
