use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_repo_groups_manager(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let groups = app.settings.repo_groups.clone();
    let active_root = app.active_tab().map(|t| t.repo.root().to_path_buf());
    let assign_lbl = t("groups.assign_active");
    let def_lbl = t("common.default");
    let del_lbl = t("common.delete");

    let mut glist = div().flex().flex_col().gap(px(4.0));
    for (i, g) in groups.into_iter().enumerate() {
        let g_assign = g.name.clone();
        let g_del = g.name.clone();
        let root_opt = active_root.clone();
        let is_default = g.name == "Repositories";
        glist = glist.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(fg)
                .child(g.name)
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("rg-assign-{i}")))
                                .cursor_pointer()
                                .text_color(accent)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(root) = &root_opt {
                                        this.settings.assign_repo_group(root, &g_assign);
                                        this.persist_settings();
                                        let msg = this
                                            .tf("toast.assigned_group", &[("group", &g_assign)]);
                                        this.notify_toast(ToastKind::Success, msg, cx);
                                    }
                                }))
                                .child(assign_lbl.clone()),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("rg-del-{i}")))
                                .cursor_pointer()
                                .text_color(if is_default { muted } else { err_fg })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !is_default {
                                        this.settings.remove_repo_group(&g_del);
                                        this.persist_settings();
                                        cx.notify();
                                    }
                                }))
                                .child(if is_default {
                                    def_lbl.clone()
                                } else {
                                    del_lbl.clone()
                                }),
                        ),
                ),
        );
    }
    (
        t("dialog.groups_title"),
        500.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(glist)
            .child(modal_field(
                t("field.new_group_name"),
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
                        t("common.close"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "rg-add",
                        t("groups.create_btn"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            let name = a.modal_input_1.read(cx).value().trim().to_string();
                            if name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.settings.add_repo_group(name);
                            a.persist_settings();
                            a.modal_input_1.update(cx, |s, cx| s.set_value("", w, cx));
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}
