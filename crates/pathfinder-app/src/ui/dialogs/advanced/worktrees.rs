use crate::state::{ActiveModal, AsyncSuccessCallback, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::{
    AnyWindowHandle, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

fn reload_worktrees_cb(wh: AnyWindowHandle) -> Option<AsyncSuccessCallback> {
    Some(Box::new(move |app, cx| {
        app.defer_in_window(wh, crate::state::PathFinderApp::open_worktrees_modal, cx);
    }))
}

pub(super) fn render_worktrees_manager(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let wts = app
        .active_tab()
        .map(|t| t.worktrees.clone())
        .unwrap_or_default();
    let open_tab_lbl = t("worktrees.open_tab");
    let rm_lbl = t("common.remove");
    let detached_lbl = t("worktrees.detached");
    let mut wlist = div().flex().flex_col().gap(px(4.0));
    for (i, w) in wts.into_iter().enumerate() {
        let p_open = w.path.clone();
        let p_rm = w.path.clone();
        wlist = wlist.child(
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
                .child(format!(
                    "{} [{}]{}",
                    w.path.display(),
                    w.branch.as_deref().unwrap_or(&detached_lbl),
                    if w.is_locked { " 🔒" } else { "" }
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("wt-open-{i}")))
                                .cursor_pointer()
                                .text_color(accent)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.modal = ActiveModal::None;
                                    let _ = this.open_repository_path(p_open.clone(), cx);
                                }))
                                .child(open_tab_lbl.clone()),
                        )
                        .when(i > 0, |el| {
                            el.child(
                                div()
                                    .id(SharedString::from(format!("wt-rm-{i}")))
                                    .cursor_pointer()
                                    .text_color(err_fg)
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        let p = p_rm.clone();
                                        let wh = w.window_handle();
                                        let busy = this.t("busy.removing_worktree").to_string();
                                        let ok = this.t("toast.removed_worktree").to_string();
                                        this.run_async_git_op_with_callback(
                                            busy,
                                            ok,
                                            move |repo| repo.remove_worktree(&p, false),
                                            reload_worktrees_cb(wh),
                                            cx,
                                        );
                                    }))
                                    .child(rm_lbl.clone()),
                            )
                        }),
                ),
        );
    }
    (
        t("dialog.worktrees_title"),
        600.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(wlist)
            .child(modal_path_field(
                t("field.worktree_dir"),
                &app.modal_input_1,
                "worktree-browse-dir",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    a.pick_folder_into_input(inp, "field.worktree_dir", false, w, cx);
                }),
            ))
            .child(modal_field(
                t("field.new_branch_opt"),
                &app.modal_input_2,
                muted,
            ))
            .child(modal_field(t("field.base_ref"), &app.modal_input_3, muted))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(secondary_btn(
                        "wt-prune",
                        t("worktrees.prune_stale"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            let wh = w.window_handle();
                            let busy = a.t("busy.pruning_worktrees").to_string();
                            let ok = a.t("toast.pruned_worktrees").to_string();
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                |repo| repo.prune_worktrees(),
                                reload_worktrees_cb(wh),
                                cx,
                            );
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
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
                                "wt-add",
                                t("worktrees.add_btn"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    let raw = a.modal_input_1.read(cx).value().trim().to_string();
                                    let base = a.modal_input_3.read(cx).value().trim().to_string();
                                    if raw.is_empty() || base.is_empty() {
                                        let msg = a.t("toast.fields_required").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    }
                                    let path = PathBuf::from(raw);
                                    let new_br =
                                        a.modal_input_2.read(cx).value().trim().to_string();
                                    let nb = (!new_br.is_empty()).then_some(new_br);
                                    let wh = w.window_handle();
                                    let busy = a.t("busy.adding_worktree").to_string();
                                    let ok = a.t("toast.added_worktree").to_string();
                                    a.run_async_git_op_with_callback(
                                        busy,
                                        ok,
                                        move |repo| repo.add_worktree(&path, &base, nb.as_deref()),
                                        reload_worktrees_cb(wh),
                                        cx,
                                    );
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
