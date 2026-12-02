use crate::state::{ActiveModal, CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_step_repo(
    app: &mut PathFinderApp,
    state: &CloneWizardState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let is_local = state.is_local_source;
    let url_field = if is_local {
        modal_path_field(
            t("clone.local_repo_path"),
            &app.modal_input_1,
            "clone-browse-src",
            t("common.browse"),
            p,
            cx,
            Box::new(|a, w, cx| {
                let inp = a.modal_input_1.clone();
                a.pick_folder_into_input(inp, "clone.local_repo_path", false, w, cx);
            }),
        )
    } else {
        modal_field(t("field.repo_url"), &app.modal_input_1, muted)
    };

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(t("clone.step_repo")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.step_repo_desc")),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(10.0))
                .text_xs()
                .child(
                    div()
                        .id("clone-src-remote")
                        .debug_selector(|| "clone-src-remote".to_string())
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .bg(if !is_local { accent } else { widget_bg })
                        .text_color(if !is_local { accent_fg } else { fg })
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let ActiveModal::CloneRepo(st) = &mut this.modal {
                                st.is_local_source = false;
                            }
                            cx.notify();
                        }))
                        .child(format!(
                            "{} {}",
                            if !is_local { "◉" } else { "○" },
                            t("clone.remote_repo")
                        )),
                )
                .child(
                    div()
                        .id("clone-src-local")
                        .debug_selector(|| "clone-src-local".to_string())
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .bg(if is_local { accent } else { widget_bg })
                        .text_color(if is_local { accent_fg } else { fg })
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let ActiveModal::CloneRepo(st) = &mut this.modal {
                                st.is_local_source = true;
                            }
                            cx.notify();
                        }))
                        .child(format!(
                            "{} {}",
                            if is_local { "◉" } else { "○" },
                            t("clone.local_repo")
                        )),
                ),
        )
        .child(url_field)
        .when(!is_local, |el| {
            el.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(t("clone.url_example")),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(secondary_btn(
                    "clone-probe-btn",
                    t("remotes.test_connection"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.probe_clone_remote_branches_async(cx);
                    }),
                ))
                .when_some(state.probe_status.clone(), |el, (ok, msg)| {
                    el.child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(if ok { ok_fg } else { err_fg })
                            .overflow_hidden()
                            .child(msg),
                    )
                }),
        )
        .into_any_element()
}
