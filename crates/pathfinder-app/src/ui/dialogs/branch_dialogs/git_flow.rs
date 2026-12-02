use crate::state::{ActiveModal, GitFlowActionKind, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::GitFlowConfig;

pub(super) fn render_git_flow_config(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.git_flow_cfg_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.gf_master"), &app.modal_input_1, muted))
            .child(modal_field(
                t("field.gf_develop"),
                &app.modal_input_2,
                muted,
            ))
            .child(modal_field(
                t("field.gf_feature"),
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
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-gf-init",
                        t("git_flow.init_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let master = a.modal_input_1.read(cx).value().trim().to_string();
                            let develop = a.modal_input_2.read(cx).value().trim().to_string();
                            let feature = a.modal_input_3.read(cx).value().trim().to_string();
                            if master.is_empty() || develop.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let cfg = GitFlowConfig {
                                master_branch: master,
                                develop_branch: develop,
                                feature_prefix: if feature.is_empty() {
                                    "feature/".to_string()
                                } else {
                                    feature
                                },
                                ..Default::default()
                            };
                            let busy = a.t("busy.git_flow_init").to_string();
                            let ok = a.t("toast.git_flow_init").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(busy, ok, move |repo| repo.git_flow_init(&cfg), cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_git_flow_action(
    app: &mut PathFinderApp,
    kind: GitFlowActionKind,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    let title_key = match kind {
        GitFlowActionKind::StartFeature => "menu.branch.gf_start_feat",
        GitFlowActionKind::FinishFeature => "menu.branch.gf_finish_feat",
        GitFlowActionKind::StartRelease => "menu.branch.gf_start_rel",
        GitFlowActionKind::FinishRelease => "menu.branch.gf_finish_rel",
        GitFlowActionKind::StartHotfix => "menu.branch.gf_start_hotfix",
        GitFlowActionKind::FinishHotfix => "menu.branch.gf_finish_hotfix",
    };
    let title_txt = t(title_key);
    let title_for_cb = title_txt.clone();
    (
        title_txt,
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.name_version"),
                &app.modal_input_1,
                muted,
            ))
            .when(
                matches!(
                    kind,
                    GitFlowActionKind::FinishRelease | GitFlowActionKind::FinishHotfix
                ),
                |el| {
                    el.child(modal_field(
                        t("field.tag_msg_opt"),
                        &app.modal_input_2,
                        muted,
                    ))
                },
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
                        "m-gfa-ok",
                        t("common.execute"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let val = a.modal_input_1.read(cx).value().trim().to_string();
                            if val.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let tag_msg = a.modal_input_2.read(cx).value().to_string();
                            a.modal = ActiveModal::None;
                            let ok = title_for_cb.clone();
                            let busy = format!("{title_for_cb}...");
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| match kind {
                                    GitFlowActionKind::StartFeature => {
                                        repo.git_flow_start_feature(&val).map(|_| ())
                                    }
                                    GitFlowActionKind::FinishFeature => {
                                        repo.git_flow_finish_feature(&val, true)
                                    }
                                    GitFlowActionKind::StartRelease => {
                                        repo.git_flow_start_release(&val).map(|_| ())
                                    }
                                    GitFlowActionKind::FinishRelease => repo
                                        .git_flow_finish_release(&val, Some(&tag_msg), true)
                                        .map(|_| ()),
                                    GitFlowActionKind::StartHotfix => {
                                        repo.git_flow_start_hotfix(&val).map(|_| ())
                                    }
                                    GitFlowActionKind::FinishHotfix => repo
                                        .git_flow_finish_hotfix(&val, Some(&tag_msg), true)
                                        .map(|_| ()),
                                },
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
