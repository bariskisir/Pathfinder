use crate::state::{CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_path_field, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_step_repo(
    app: &mut PathFinderApp,
    state: &CloneWizardState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let url_field = modal_path_field(
        t("clone.repo_url_or_path"),
        &app.modal_input_1,
        "clone-browse-src",
        t("common.browse"),
        p,
        cx,
        Box::new(|a, w, cx| {
            let inp = a.modal_input_1.clone();
            a.pick_folder_into_input(inp, "clone.local_repo_path", false, w, cx);
        }),
    );

    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(url_field)
        .child(
            div()
                .w_full()
                .whitespace_normal()
                .text_xs()
                .text_color(muted)
                .child(t("clone.url_example")),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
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
                            .min_w(px(120.0))
                            .text_xs()
                            .text_color(if ok { ok_fg } else { err_fg })
                            .whitespace_normal()
                            .child(msg),
                    )
                }),
        )
        .into_any_element()
}
