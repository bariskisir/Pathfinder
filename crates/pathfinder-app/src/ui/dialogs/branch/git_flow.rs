//! Configure Git-Flow modal supporting Light (feature branches only) and Full
//! (feature, release, hotfix, support branches + version tags) naming schemes.

use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{AppCtxFn, primary_btn, secondary_btn};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{GitFlowConfig, GitFlowMode};

fn labeled_row(
    label: String,
    input: &Entity<InputState>,
    label_color: gpui_kit::Hsla,
) -> impl IntoElement + use<> {
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .w(px(164.0))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .text_xs()
                .text_color(label_color)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(Input::new(input).small()),
        )
}

fn radio_option(
    id: &'static str,
    label: String,
    selected: bool,
    p: &PathFinderPalette,
    on_click: AppCtxFn,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(2.0))
        .text_xs()
        .text_color(fg)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(if selected { accent } else { border })
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |el| {
                    el.child(div().w(px(8.0)).h(px(8.0)).rounded(px(4.0)).bg(accent))
                }),
        )
        .child(label)
}

pub(super) fn render_git_flow_config(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let mode = app.gf_cfg_mode;
    let remote_val = app.gf_cfg_remote.clone();
    let remote_open = app.gf_remote_picker_open;

    let mut remotes: Vec<String> = app
        .active_tab()
        .map(|tab| tab.remotes.iter().map(|r| r.name.clone()).collect())
        .unwrap_or_default();
    if remotes.is_empty() {
        remotes.push("origin".to_string());
    }
    if !remote_val.is_empty() && !remotes.contains(&remote_val) {
        remotes.insert(0, remote_val.clone());
    }

    let header = div()
        .w_full()
        .pb(px(10.0))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(t("git_flow.cfg_heading")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("git_flow.cfg_subtitle")),
                ),
        )
        .child(
            Icon::new(IconName::GitBranch)
                .size(px(28.0))
                .text_color(muted),
        );

    let mode_row = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(10.0))
        .child(
            div()
                .w(px(164.0))
                .flex_shrink_0()
                .pt(px(2.0))
                .flex()
                .justify_end()
                .text_xs()
                .text_color(muted)
                .child(t("git_flow.type_label")),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(radio_option(
                    "gf-mode-light",
                    t("git_flow.mode_light"),
                    mode == GitFlowMode::Light,
                    p,
                    Box::new(|this, cx| {
                        this.gf_cfg_mode = GitFlowMode::Light;
                        cx.notify();
                    }),
                    cx,
                ))
                .child(radio_option(
                    "gf-mode-full",
                    t("git_flow.mode_full"),
                    mode == GitFlowMode::Full,
                    p,
                    Box::new(|this, cx| {
                        this.gf_cfg_mode = GitFlowMode::Full;
                        cx.notify();
                    }),
                    cx,
                )),
        );

    let mut remote_menu = div()
        .w_full()
        .mt(px(3.0))
        .p(px(3.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.menu_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(1.0));
    for (idx, rname) in remotes.iter().enumerate() {
        let r_sel = rname.clone();
        let active = *rname == remote_val;
        remote_menu = remote_menu.child(
            div()
                .id(SharedString::from(format!("gf-rem-opt-{idx}")))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .bg(if active {
                    color_to_hsla(p.accent_blue)
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if active {
                    color_to_hsla(p.accent_blue_fg)
                } else {
                    fg
                })
                .hover(move |s| if active { s } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.gf_cfg_remote = r_sel.clone();
                    this.gf_remote_picker_open = false;
                    cx.notify();
                }))
                .child(rname.clone()),
        );
    }

    let remote_row = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(10.0))
        .child(
            div()
                .w(px(164.0))
                .flex_shrink_0()
                .pt(px(5.0))
                .flex()
                .justify_end()
                .text_xs()
                .text_color(muted)
                .child(t("git_flow.remote_label")),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("gf-remote-btn")
                        .h(px(26.0))
                        .px(px(8.0))
                        .rounded(px(4.0))
                        .bg(widget_bg)
                        .border_1()
                        .border_color(border)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .text_color(fg)
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.gf_remote_picker_open = !this.gf_remote_picker_open;
                            cx.notify();
                        }))
                        .child(if remote_val.is_empty() {
                            "origin".to_string()
                        } else {
                            remote_val
                        })
                        .child(div().text_color(muted).child("▾")),
                )
                .when(remote_open, |el| el.child(remote_menu)),
        );

    let mut form = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(header)
        .child(mode_row);

    if mode == GitFlowMode::Light {
        form = form
            .child(labeled_row(
                t("git_flow.main_dev_branch"),
                &app.gf_master_input,
                muted,
            ))
            .child(labeled_row(
                t("git_flow.prefix_feature_long"),
                &app.gf_feature_input,
                muted,
            ))
            .child(remote_row);
    } else {
        form = form
            .child(labeled_row(
                t("field.gf_develop"),
                &app.gf_develop_input,
                muted,
            ))
            .child(labeled_row(
                t("field.gf_master"),
                &app.gf_master_input,
                muted,
            ))
            .child(remote_row)
            .child(
                div()
                    .w_full()
                    .pt(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(t("git_flow.prefixes_heading")),
                    )
                    .child(div().flex_1().h(px(1.0)).bg(border)),
            )
            .child(labeled_row(
                t("git_flow.prefix_feature"),
                &app.gf_feature_input,
                muted,
            ))
            .child(labeled_row(
                t("git_flow.prefix_release"),
                &app.gf_release_input,
                muted,
            ))
            .child(labeled_row(
                t("git_flow.prefix_hotfix"),
                &app.gf_hotfix_input,
                muted,
            ))
            .child(labeled_row(
                t("git_flow.prefix_support"),
                &app.gf_support_input,
                muted,
            ))
            .child(labeled_row(
                t("git_flow.prefix_version_tag"),
                &app.gf_version_tag_input,
                muted,
            ));
    }

    let footer = div()
        .w_full()
        .pt(px(8.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .child(secondary_btn(
            "gf-reset-defaults",
            t("git_flow.reset_defaults"),
            p,
            cx,
            Box::new(PathFinderApp::reset_git_flow_config_defaults),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(primary_btn(
                    "m-gf-init",
                    t("common.ok"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        let mode = a.gf_cfg_mode;
                        let master = a.gf_master_input.read(cx).value().trim().to_string();
                        let develop_raw = a.gf_develop_input.read(cx).value().trim().to_string();
                        let develop = if mode == GitFlowMode::Light {
                            master.clone()
                        } else {
                            develop_raw
                        };
                        if master.is_empty() || develop.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let or_def = |v: String, def: &str| {
                            if v.is_empty() { def.to_string() } else { v }
                        };
                        let cfg = GitFlowConfig {
                            mode,
                            master_branch: master,
                            develop_branch: develop,
                            remote: or_def(a.gf_cfg_remote.trim().to_string(), "origin"),
                            feature_prefix: or_def(
                                a.gf_feature_input.read(cx).value().trim().to_string(),
                                "feature/",
                            ),
                            release_prefix: or_def(
                                a.gf_release_input.read(cx).value().trim().to_string(),
                                "release/",
                            ),
                            hotfix_prefix: or_def(
                                a.gf_hotfix_input.read(cx).value().trim().to_string(),
                                "hotfix/",
                            ),
                            support_prefix: or_def(
                                a.gf_support_input.read(cx).value().trim().to_string(),
                                "support/",
                            ),
                            version_tag_prefix: a
                                .gf_version_tag_input
                                .read(cx)
                                .value()
                                .trim()
                                .to_string(),
                        };
                        let cfg_saved = cfg.clone();
                        let busy = a.t("busy.git_flow_init").to_string();
                        let ok = a.t("toast.git_flow_init").to_string();
                        a.modal = ActiveModal::None;
                        a.run_async_git_op_with_callback(
                            busy,
                            ok,
                            move |repo| repo.git_flow_init(&cfg),
                            Some(Box::new(move |app, cx| {
                                if let Some(tab) = app.active_tab_mut() {
                                    tab.git_flow_cfg = Some(cfg_saved);
                                }
                                cx.notify();
                            })),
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
                        a.modal = ActiveModal::None;
                        cx.notify();
                    }),
                )),
        );

    (
        t("dialog.git_flow_cfg_title"),
        490.0,
        form.child(footer).into_any_element(),
    )
}
