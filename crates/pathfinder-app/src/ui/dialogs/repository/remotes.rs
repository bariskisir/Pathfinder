use super::remotes_actions::render_remote_actions;
use super::remotes_list::render_remote_list;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_manage_remotes(
    app: &mut PathFinderApp,
    editing_remote: Option<String>,
    fetch_after_add: bool,
    test_status: Option<(bool, String)>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);
    let ok_fg = color_to_hsla(p.git_added);

    let rlist = render_remote_list(app, editing_remote.as_deref(), fetch_after_add, &cat, p, cx);
    let is_editing = editing_remote.is_some();
    let editing_for_toggle = editing_remote.clone();
    let editing_for_save = editing_remote.clone();
    let test_status_for_toggle = test_status.clone();

    (
        t("dialog.manage_remotes_title"),
        620.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(rlist)
            .child(div().h(px(1.0)).w_full().bg(border))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(if let Some(ref cur) = editing_remote {
                        cat.tf("remotes.editing_heading", &[("name", cur)])
                    } else {
                        t("remotes.add_heading")
                    }),
            )
            .child(modal_field(
                t("field.remote_name"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(t("field.fetch_url"), &app.modal_input_2, muted))
            .child(modal_field(
                t("field.push_url_opt"),
                &app.modal_input_3,
                muted,
            ))
            .when(!is_editing, |el| {
                el.child(
                    div()
                        .id("rem-fetch-after")
                        .cursor_pointer()
                        .text_xs()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.modal = ActiveModal::ManageRemotes {
                                editing_remote: editing_for_toggle.clone(),
                                fetch_after_add: !fetch_after_add,
                                test_status: test_status_for_toggle.clone(),
                            };
                            cx.notify();
                        }))
                        .child(format!(
                            "{} {}",
                            if fetch_after_add { "☑" } else { "☐" },
                            t("remotes.fetch_after_add")
                        )),
                )
            })
            .when_some(test_status, |el, (ok, msg)| {
                el.child(
                    div()
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(4.0))
                        .bg(btn_bg)
                        .border_1()
                        .border_color(if ok { ok_fg } else { err_fg })
                        .text_xs()
                        .text_color(if ok { ok_fg } else { err_fg })
                        .child(format!("{} {msg}", if ok { "✓" } else { "✕" })),
                )
            })
            .child(render_remote_actions(
                is_editing,
                editing_for_save,
                fetch_after_add,
                &cat,
                p,
                cx,
            ))
            .into_any_element(),
    )
}

pub(super) fn render_remote_info(
    name: String,
    fetch_url: String,
    push_url: String,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let show_separate_push = !push_url.is_empty() && push_url != fetch_url;

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(accent)
                        .child(name),
                )
                .child(
                    div()
                        .font_family("Consolas")
                        .text_color(fg)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(fetch_url),
                ),
        )
        .when(show_separate_push, |el| {
            el.child(
                div()
                    .font_family("Consolas")
                    .text_color(muted)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(format!("push → {push_url}")),
            )
        })
}

pub(super) fn render_rename_remote(
    app: &mut PathFinderApp,
    old_name: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.rename_remote_title", &[("name", &old_name)]),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.remote_name"),
                &app.modal_input_1,
                muted,
            ))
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
                        "m-rrem-ok",
                        t("common.rename"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let new_name = a.modal_input_1.read(cx).value().trim().to_string();
                            if new_name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let old = old_name.clone();
                            let busy = a.tf("busy.renaming_remote", &[("name", &old)]);
                            let ok = a.tf("toast.renamed_remote", &[("name", &new_name)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.rename_remote(&old, &new_name),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
