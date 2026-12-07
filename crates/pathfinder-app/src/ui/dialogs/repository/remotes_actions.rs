use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::FetchOptions;

pub(super) fn render_remote_actions(
    is_editing: bool,
    editing_for_save: Option<String>,
    fetch_after_add: bool,
    cat: &Catalog,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(secondary_btn(
            "m-test-rem",
            t("remotes.test_connection"),
            p,
            cx,
            Box::new(|a, _, cx| {
                let url = a.modal_input_2.read(cx).value().trim().to_string();
                a.test_remote_url_async(url, cx);
            }),
        ))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .when(is_editing, |el| {
                    el.child(secondary_btn(
                        "m-cancel-edit-rem",
                        t("remotes.cancel_edit"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            a.open_manage_remotes_modal(w, cx);
                        }),
                    ))
                })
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
                    "m-add-rem",
                    if is_editing {
                        t("remotes.save_remote")
                    } else {
                        t("remotes.add_remote")
                    },
                    p,
                    cx,
                    Box::new(move |a, w, cx| {
                        let name = a.modal_input_1.read(cx).value().trim().to_string();
                        let fetch_url = a.modal_input_2.read(cx).value().trim().to_string();
                        let push_raw = a.modal_input_3.read(cx).value().trim().to_string();
                        if name.is_empty() || fetch_url.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let push_opt = (!push_raw.is_empty()).then_some(push_raw);
                        let wh = w.window_handle();

                        if let Some(old_name) = editing_for_save.clone() {
                            let busy = a.tf("busy.updating_remote", &[("name", &name)]);
                            let ok = a.tf("toast.updated_remote", &[("name", &name)]);
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| {
                                    repo.update_remote(
                                        &old_name,
                                        &name,
                                        &fetch_url,
                                        push_opt.as_deref(),
                                    )
                                },
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_manage_remotes_modal,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        } else {
                            let prune = a.settings.fetch_prune;
                            let tags = a.settings.fetch_tags;
                            let busy = a.tf("busy.adding_remote", &[("name", &name)]);
                            let ok = a.tf("toast.added_remote", &[("name", &name)]);
                            let name_fetch = name.clone();
                            a.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| {
                                    repo.add_remote_full(&name, &fetch_url, push_opt.as_deref())?;
                                    if fetch_after_add {
                                        let _ = repo.fetch(&FetchOptions {
                                            remote: Some(name_fetch),
                                            all: false,
                                            prune,
                                            tags,
                                        });
                                    }
                                    Ok(())
                                },
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_manage_remotes_modal,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }
                    }),
                )),
        )
}
