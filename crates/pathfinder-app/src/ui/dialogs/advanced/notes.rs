use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::GitNoteEntry;

pub(super) fn render_notes_manager(
    app: &mut PathFinderApp,
    namespace: String,
    notes: Vec<GitNoteEntry>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let del_lbl = t("common.delete");
    let mut nlist = div()
        .id("notes-scroll")
        .max_h(px(180.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(4.0));
    for (i, n) in notes.into_iter().enumerate() {
        let c_rm = n.commit_hash.clone();
        let ns_rm = namespace.clone();
        nlist = nlist.child(
            div()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .flex()
                .justify_between()
                .text_xs()
                .child(format!(
                    "{}: {}",
                    pathfinder_core::truncate_chars(&n.commit_hash, 7),
                    n.message
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("note-rm-{i}")))
                        .cursor_pointer()
                        .text_color(err_fg)
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let c = c_rm.clone();
                            let ns = ns_rm.clone();
                            let ns_cb = ns_rm.clone();
                            let wh = w.window_handle();
                            let busy = this.t("busy.removing_note").to_string();
                            let ok = this.t("toast.removed_note").to_string();
                            this.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| {
                                    let ns_opt = (!ns.trim().is_empty()).then_some(ns.as_str());
                                    repo.remove_note(&c, ns_opt)
                                },
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        move |a, w, cx| a.open_notes_manager(None, ns_cb, w, cx),
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }))
                        .child(del_lbl.clone()),
                ),
        );
    }
    (
        t("dialog.notes_title"),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(nlist)
            .child(modal_field(
                t("field.target_ref"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(t("field.note_text"), &app.modal_input_2, muted))
            .child(modal_field(
                t("field.note_namespace"),
                &app.modal_input_3,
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
                        "note-save",
                        t("notes.save_btn"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            let commit = a.modal_input_1.read(cx).value().trim().to_string();
                            let msg = a.modal_input_2.read(cx).value().trim().to_string();
                            if commit.is_empty() || msg.is_empty() {
                                let warn = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, warn, cx);
                                return;
                            }
                            let ns = a.modal_input_3.read(cx).value().trim().to_string();
                            let commit_cb = commit.clone();
                            let ns_cb = ns.clone();
                            let wh = w.window_handle();
                            let busy = a.t("busy.saving_note").to_string();
                            let ok = a.t("toast.saved_note").to_string();
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| {
                                    let ns_opt = (!ns.trim().is_empty()).then_some(ns.as_str());
                                    repo.set_note(&commit, &msg, ns_opt)
                                },
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        move |a, w, cx| {
                                            a.open_notes_manager(Some(commit_cb), ns_cb, w, cx)
                                        },
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
