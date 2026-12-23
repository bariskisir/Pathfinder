use super::*;

pub(crate) fn render_add_ignore_rule(
    app: &mut PathFinderApp,
    local_exclude: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.ignore_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.ignore_pattern"), &app.modal_input_1, muted))
            .child(
                div()
                    .id("ign-local")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::AddIgnoreRule { local_exclude: !local_exclude };
                        cx.notify();
                    }))
                    .child(format!("{} {}", if local_exclude { "☑" } else { "☐" }, t("ignore.local_exclude"))),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "ign-ok",
                        t("ignore.add_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let pat = a.modal_input_1.read(cx).value().trim().to_string();
                            if pat.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.adding_ignore").to_string();
                            let ok = a.t("toast.added_ignore").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.add_ignore_rule(&pat, local_exclude),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
