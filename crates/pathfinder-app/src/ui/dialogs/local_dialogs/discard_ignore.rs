use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_discard_confirm(
    app: &mut PathFinderApp,
    paths: Vec<String>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let paths_a = paths.clone();
    let paths_b = paths.clone();
    let count_s = paths.len().to_string();
    (
        t("dialog.discard_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(fg)
                    .child(cat.tf("confirm.discard_changes", &[("count", &count_s)])),
            )
            .child(
                div()
                    .id("disc-files-list")
                    .max_h(px(160.0))
                    .overflow_y_scrollbar()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(muted)
                    .child(paths.join("\n")),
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
                    .child(secondary_btn(
                        "disc-stash",
                        t("discard.backup_and_discard"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| a.execute_discard(&paths_a, true, cx)),
                    ))
                    .child(danger_btn(
                        "disc-ok",
                        t("discard.permanently"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| a.execute_discard(&paths_b, false, cx)),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_add_ignore_rule(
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
            .child(modal_field(
                t("field.ignore_pattern"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .id("ign-local")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::AddIgnoreRule {
                            local_exclude: !local_exclude,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if local_exclude { "☑" } else { "☐" },
                        t("ignore.local_exclude")
                    )),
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
