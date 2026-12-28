mod branch_ops;
mod checkout_upstream;
#[path = "flow/git_flow.rs"]
mod git_flow;
#[path = "flow/git_flow_action.rs"]
mod git_flow_action;
mod integration;
mod rebase_to_head;
mod reset;
mod tag;

use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};

fn create_button(
    id: &'static str,
    label: String,
    primary: bool,
    enabled: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    action: crate::ui::widgets::AppActionFn,
) -> gpui_kit::AnyElement {
    if !enabled {
        return div()
            .px(px(12.))
            .py(px(5.))
            .rounded(px(f32::from(p.control_radius_px)))
            .text_xs()
            .bg(crate::theme_bridge::color_to_hsla(p.widget_bg))
            .text_color(crate::theme_bridge::color_to_hsla(p.muted_fg))
            .child(label)
            .into_any_element();
    }
    if primary {
        crate::ui::widgets::primary_btn(id, label, p, cx, action)
    } else {
        crate::ui::widgets::secondary_btn(id, label, p, cx, action)
    }
}

pub fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    match modal {
        ActiveModal::CreateBranch => branch_ops::render_create_branch(app, p, cx),
        ActiveModal::CheckoutRef => checkout_upstream::render_checkout_ref(app, p, cx),
        ActiveModal::RenameBranch { old_name } => branch_ops::render_rename_branch(app, old_name, p, cx),
        ActiveModal::SetUpstream { branch } => checkout_upstream::render_set_upstream(app, branch, p, cx),
        ActiveModal::Integration(picker) => integration::render(app, &picker, p, cx),
        ActiveModal::RebaseToHead { autostash } => rebase_to_head::render_rebase_to_head(app, autostash, p, cx),
        ActiveModal::ResetToRef { target: _, mode } => reset::render_reset_to_ref(app, mode, p, cx),
        ActiveModal::CreateTag { target, annotated, gpg_sign } => {
            tag::render_create_tag(app, target, annotated, gpg_sign, p, cx)
        }
        ActiveModal::GitFlowConfig => git_flow::render_git_flow_config(app, p, cx),
        ActiveModal::GitFlowAction(kind) => git_flow_action::render_git_flow_action(app, kind, p, cx),
        _ => unreachable!(),
    }
}
