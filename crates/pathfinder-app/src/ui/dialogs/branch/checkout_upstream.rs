use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_checkout_ref(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.checkout_ref_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.target_ref"),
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
                        "m-co-ok",
                        t("common.checkout"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let target = a.modal_input_1.read(cx).value().trim().to_string();
                            if target.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.modal = ActiveModal::None;
                            a.checkout_ref(&target, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_set_upstream(
    app: &mut PathFinderApp,
    branch: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let editor_bg = color_to_hsla(p.editor_bg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut remote_options: Vec<String> = app
        .active_tab()
        .map(|tab| {
            tab.branches
                .iter()
                .filter(|b| b.is_remote && !b.name.ends_with("/HEAD"))
                .map(|b| b.name.clone())
                .collect()
        })
        .unwrap_or_default();
    let selected = app.modal_input_1.read(cx).value().trim().to_string();
    let current_val = if !selected.is_empty() {
        selected
    } else if let Some(first) = remote_options.first() {
        first.clone()
    } else {
        format!("origin/{branch}")
    };
    if !remote_options.contains(&current_val) && !current_val.is_empty() {
        remote_options.insert(0, current_val.clone());
    }
    let picker_open = app.set_upstream_picker_open;

    let mut dropdown_list = div()
        .id("set-up-dropdown-list")
        .max_h(px(190.0))
        .overflow_y_scrollbar()
        .rounded(px(4.0))
        .bg(editor_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col();

    for (idx, opt) in remote_options.iter().enumerate() {
        let is_cur = opt == &current_val;
        let opt_val = opt.clone();
        dropdown_list = dropdown_list.child(
            div()
                .id(SharedString::from(format!("set-up-opt-{idx}")))
                .px(px(8.0))
                .py(px(5.0))
                .cursor_pointer()
                .text_xs()
                .bg(if is_cur { sel_bg } else { editor_bg })
                .text_color(if is_cur { sel_fg } else { fg })
                .hover(move |s| if is_cur { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |a, _, w, cx| {
                    a.modal_input_1
                        .update(cx, |s, cx| s.set_value(opt_val.clone(), w, cx));
                    a.set_upstream_picker_open = false;
                    cx.notify();
                }))
                .child(opt.clone()),
        );
    }

    let ok_val = current_val.clone();
    (
        t("dialog.set_tracked_branch_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .pb(px(10.0))
                    .border_b_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(t("branch.select_tracked_heading")),
                    )
                    .child(
                        div().text_xs().text_color(muted).child(
                            cat.tf("branch.select_tracked_subtitle", &[("branch", &branch)]),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(fg)
                                    .child(t("field.tracked_branch")),
                            )
                            .child(
                                div()
                                    .id("set-up-picker-btn")
                                    .debug_selector(|| "set-up-picker-btn".to_string())
                                    .flex_1()
                                    .h(px(28.0))
                                    .px(px(8.0))
                                    .rounded(px(4.0))
                                    .bg(editor_bg)
                                    .border_1()
                                    .border_color(if picker_open { accent } else { border })
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(fg)
                                    .hover(move |s| s.bg(hover))
                                    .on_click(cx.listener(|a, _, _, cx| {
                                        a.set_upstream_picker_open = !a.set_upstream_picker_open;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(current_val),
                                    )
                                    .child(div().text_color(muted).child("▾")),
                            ),
                    )
                    .when(picker_open, |el| el.child(dropdown_list)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(primary_btn(
                        "m-up-ok",
                        t("common.ok"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let typed = a.modal_input_1.read(cx).value().trim().to_string();
                            let up = if typed.is_empty() {
                                ok_val.clone()
                            } else {
                                typed
                            };
                            if up.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let br = branch.clone();
                            let busy = a.t("busy.updating_upstream").to_string();
                            let ok = a.t("toast.updated_upstream").to_string();
                            a.set_upstream_picker_open = false;
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.set_upstream(&br, &up),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.set_upstream_picker_open = false;
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}
