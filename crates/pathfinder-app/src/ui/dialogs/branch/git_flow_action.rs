//! Git-Flow workflow action modals (`Start Feature`, `Integrate Develop`, `Finish Feature`,
//! `Start Hotfix`, `Finish Hotfix`, `Start Release`, `Finish Release`, `Start Support Branch`)
//! with live resulting branch preview and selectable base branch picker.

use crate::state::{ActiveModal, GitFlowActionKind, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_git_flow_action(
    app: &mut PathFinderApp,
    kind: GitFlowActionKind,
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

    let cfg = app
        .active_tab()
        .and_then(|tab| tab.git_flow_cfg.clone())
        .unwrap_or_default();
    let head = app
        .active_tab()
        .and_then(|tab| tab.status.branch.head_name.clone())
        .unwrap_or_default();
    let mut local_branches: Vec<String> = app
        .active_tab()
        .map(|tab| {
            tab.branches
                .iter()
                .filter(|b| !b.is_remote)
                .map(|b| b.name.clone())
                .collect()
        })
        .unwrap_or_default();
    let base_val = app.gf_action_base.clone();
    if !base_val.is_empty() && !local_branches.contains(&base_val) {
        local_branches.insert(0, base_val.clone());
    }
    let base_open = app.gf_base_picker_open;

    let is_start = matches!(
        kind,
        GitFlowActionKind::StartFeature
            | GitFlowActionKind::StartHotfix
            | GitFlowActionKind::StartRelease
            | GitFlowActionKind::StartSupport
    );
    let is_integrate = kind == GitFlowActionKind::IntegrateDevelop;

    let (title_txt, heading, subtitle, name_label, prefix, ok_label) = match kind {
        GitFlowActionKind::StartFeature => (
            t("git_flow.title_start_feature"),
            t("git_flow.heading_start_feature"),
            cat.tf("git_flow.sub_fork_from", &[("base", &base_val)]),
            t("git_flow.field_feature_name"),
            cfg.feature_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartHotfix => (
            t("git_flow.title_start_hotfix"),
            t("git_flow.heading_start_hotfix"),
            cat.tf("git_flow.sub_fork_from", &[("base", &base_val)]),
            t("git_flow.field_hotfix_name"),
            cfg.hotfix_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartRelease => (
            t("git_flow.title_start_release"),
            t("git_flow.heading_start_release"),
            cat.tf("git_flow.sub_fork_from", &[("base", &base_val)]),
            t("git_flow.field_release_name"),
            cfg.release_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::StartSupport => (
            t("git_flow.title_start_support"),
            t("git_flow.heading_start_support"),
            cat.tf("git_flow.sub_fork_from", &[("base", &base_val)]),
            t("git_flow.field_support_name"),
            cfg.support_prefix,
            t("git_flow.btn_start"),
        ),
        GitFlowActionKind::IntegrateDevelop => (
            t("menu.branch.gf_integrate_dev"),
            t("git_flow.heading_integrate_dev"),
            cat.tf(
                "git_flow.sub_integrate_dev",
                &[("base", &base_val), ("branch", &head)],
            ),
            String::new(),
            String::new(),
            t("git_flow.btn_integrate"),
        ),
        GitFlowActionKind::FinishFeature => (
            t("menu.branch.gf_finish_feat"),
            t("menu.branch.gf_finish_feat"),
            cat.tf("git_flow.sub_finish_into", &[("base", &base_val)]),
            t("git_flow.field_feature_name"),
            cfg.feature_prefix,
            t("git_flow.btn_finish"),
        ),
        GitFlowActionKind::FinishHotfix => (
            t("menu.branch.gf_finish_hotfix"),
            t("menu.branch.gf_finish_hotfix"),
            cat.tf("git_flow.sub_finish_into", &[("base", &cfg.master_branch)]),
            t("git_flow.field_hotfix_name"),
            cfg.hotfix_prefix,
            t("git_flow.btn_finish"),
        ),
        GitFlowActionKind::FinishRelease => (
            t("menu.branch.gf_finish_rel"),
            t("menu.branch.gf_finish_rel"),
            cat.tf("git_flow.sub_finish_into", &[("base", &cfg.master_branch)]),
            t("git_flow.field_release_name"),
            cfg.release_prefix,
            t("git_flow.btn_finish"),
        ),
    };

    let current_name = app.modal_input_1.read(cx).value().trim().to_string();
    let resulting_branch = format!("{prefix}{current_name}");
    let resulting_text = cat.tf(
        "git_flow.resulting_branch",
        &[("branch", &resulting_branch)],
    );
    let title_for_cb = title_txt.clone();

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
                        .child(heading),
                )
                .child(div().text_xs().text_color(muted).child(subtitle)),
        )
        .child(
            Icon::new(if is_start {
                IconName::GitBranchPlus
            } else {
                IconName::GitMerge
            })
            .size(px(26.0))
            .text_color(color_to_hsla(p.git_added)),
        );

    let mut base_menu = div()
        .id("gf-base-menu-scroll")
        .w_full()
        .mt(px(3.0))
        .max_h(px(140.0))
        .overflow_y_scroll()
        .p(px(3.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.menu_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(1.0));
    for (idx, bname) in local_branches.iter().enumerate() {
        let b_sel = bname.clone();
        let active = *bname == base_val;
        base_menu = base_menu.child(
            div()
                .id(SharedString::from(format!("gf-base-opt-{idx}")))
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
                    this.gf_action_base = b_sel.clone();
                    this.gf_base_picker_open = false;
                    cx.notify();
                }))
                .child(bname.clone()),
        );
    }

    let base_row = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(10.0))
        .child(
            div()
                .w(px(108.0))
                .flex_shrink_0()
                .pt(px(5.0))
                .flex()
                .justify_end()
                .text_xs()
                .text_color(muted)
                .child(t("git_flow.field_base")),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("gf-base-btn")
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
                            this.gf_base_picker_open = !this.gf_base_picker_open;
                            cx.notify();
                        }))
                        .child(base_val)
                        .child(div().text_color(muted).child("▾")),
                )
                .when(base_open, |el| el.child(base_menu)),
        );

    let mut body = div().flex().flex_col().gap(px(10.0)).child(header);
    if !is_integrate {
        body = body.child(
            div()
                .w_full()
                .flex()
                .items_start()
                .gap(px(10.0))
                .child(
                    div()
                        .w(px(108.0))
                        .flex_shrink_0()
                        .pt(px(5.0))
                        .flex()
                        .justify_end()
                        .text_xs()
                        .text_color(muted)
                        .child(name_label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(Input::new(&app.modal_input_1).small())
                        .when(is_start, |el| {
                            el.child(div().text_xs().text_color(muted).child(resulting_text))
                        }),
                ),
        );
    }
    if is_start {
        body = body.child(base_row);
    }
    if matches!(
        kind,
        GitFlowActionKind::FinishRelease | GitFlowActionKind::FinishHotfix
    ) {
        body = body.child(modal_field(
            t("field.tag_msg_opt"),
            &app.modal_input_2,
            muted,
        ));
    }

    let footer = div()
        .pt(px(6.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .justify_end()
        .gap(px(8.0))
        .child(primary_btn(
            "m-gfa-ok",
            ok_label,
            p,
            cx,
            Box::new(move |a, _, cx| {
                let val = a.modal_input_1.read(cx).value().trim().to_string();
                if !is_integrate && val.is_empty() {
                    let msg = a.t("toast.fields_required").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                    return;
                }
                let tag_msg = a.modal_input_2.read(cx).value().to_string();
                let base_opt = (!a.gf_action_base.trim().is_empty())
                    .then(|| a.gf_action_base.trim().to_string());
                a.modal = ActiveModal::None;
                let ok = title_for_cb.clone();
                let busy = format!("{title_for_cb}...");
                a.run_async_git_op(
                    busy,
                    ok,
                    move |repo| match kind {
                        GitFlowActionKind::StartFeature => repo
                            .git_flow_start_feature_from(&val, base_opt.as_deref())
                            .map(|_| ()),
                        GitFlowActionKind::IntegrateDevelop => repo.git_flow_integrate_develop(),
                        GitFlowActionKind::FinishFeature => {
                            repo.git_flow_finish_feature(&val, true)
                        }
                        GitFlowActionKind::StartHotfix => repo
                            .git_flow_start_hotfix_from(&val, base_opt.as_deref())
                            .map(|_| ()),
                        GitFlowActionKind::FinishHotfix => repo
                            .git_flow_finish_hotfix(&val, Some(&tag_msg), true)
                            .map(|_| ()),
                        GitFlowActionKind::StartRelease => repo
                            .git_flow_start_release_from(&val, base_opt.as_deref())
                            .map(|_| ()),
                        GitFlowActionKind::FinishRelease => repo
                            .git_flow_finish_release(&val, Some(&tag_msg), true)
                            .map(|_| ()),
                        GitFlowActionKind::StartSupport => repo
                            .git_flow_start_support(&val, base_opt.as_deref())
                            .map(|_| ()),
                    },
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
        ));

    (title_txt, 470.0, body.child(footer).into_any_element())
}
