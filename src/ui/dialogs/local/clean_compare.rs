use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render_clean_working_tree(
    app: &mut PathFinderApp,
    include_dirs: bool,
    scope: crate::git::CleanScope,
    preview: Option<Vec<String>>,
    request: uuid::Uuid,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let loading = preview.is_none();
    let preview = preview.unwrap_or_default();
    let count_s = preview.len().to_string();

    (
        t("dialog.clean_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(12.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("cln-dirs")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_clean_dialog(!include_dirs, scope, cx);
                            }))
                            .child(format!(
                                "{} {}",
                                if include_dirs { "☑" } else { "☐" },
                                t("clean.include_dirs")
                            )),
                    )
                    .children(
                        [
                            ("cln-untracked", crate::git::CleanScope::Untracked, "clean.untracked"),
                            ("cln-ignored-only", crate::git::CleanScope::Ignored, "clean.ignored"),
                            ("cln-ign", crate::git::CleanScope::Both, "clean.include_ignored"),
                        ]
                        .into_iter()
                        .map(|(id, choice, key)| {
                            div()
                                .id(id)
                                .debug_selector(move || id.to_string())
                                .cursor_pointer()
                                .on_click(
                                    cx.listener(move |a, _, _, cx| a.open_clean_dialog(include_dirs, choice, cx)),
                                )
                                .child(format!("{} {}", if scope == choice { "◉" } else { "○" }, t(key)))
                        }),
                    ),
            )
            .child(
                div()
                    .id("cln-preview")
                    .max_h(px(200.0))
                    .overflow_y_scrollbar()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .text_xs()
                    .text_color(muted)
                    .child(if loading {
                        t("busy.scanning_untracked")
                    } else if preview.is_empty() {
                        t("clean.no_items")
                    } else {
                        preview.join("\n")
                    }),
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
                    .children((!preview.is_empty()).then(|| {
                        danger_btn(
                            "cln-exec",
                            cat.tf("clean.execute_btn", &[("count", &count_s)]),
                            p,
                            cx,
                            Box::new(move |a, _, cx| {
                                a.execute_clean(request, cx);
                            }),
                        )
                    })),
            )
            .into_any_element(),
    )
}

pub(super) fn render_compare_refs(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.compare_refs_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.base_ref"), &app.modal_input_1, muted))
            .child(modal_field(t("field.compare_target_ref"), &app.modal_input_2, muted))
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
                        "cmp-go",
                        t("compare.btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let b = a.modal_input_1.read(cx).value().trim().to_string();
                            let tgt = a.modal_input_2.read(cx).value().trim().to_string();
                            if b.is_empty() || tgt.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.run_compare_refs(b, tgt, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
