use crate::assets::PathfinderIcon;
use crate::foundation::{Perspective, open_url};
use crate::review::{MergePullRequestMethod, PullRequestState, PullRequestSummary};
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, toggle_pill_btn};
use crate::ui::widgets::pf_icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px,
};

pub(super) fn render_action_bar(
    app: &PathFinderApp,
    state: &ReviewBoardState,
    pr: &PullRequestSummary,
    on_this_pr_branch: bool,
    p: &crate::foundation::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let num = pr.number;
    let merge_open = state.merge_panel_open;
    let pr_for_checkout = pr.clone();
    let pr_for_wt = pr.clone();
    let web_url = pr.web_url.clone();

    let mut actions = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(6.0))
        .child(pill_btn(
            "rb-test-local".into(),
            if on_this_pr_branch { t("review.update_local_branch") } else { t("review.checkout_local_branch") },
            accent,
            accent_fg,
            cx.listener(move |this, _, _, cx| this.checkout_pr_for_testing_async(pr_for_checkout.clone(), cx)),
        ))
        .child(pill_btn(
            "rb-test-worktree".into(),
            t("review.test_in_worktree"),
            widget_bg,
            fg,
            cx.listener(move |this, _, _, cx| this.checkout_pr_in_worktree_async(pr_for_wt.clone(), cx)),
        ));

    if pr.state == PullRequestState::Open {
        actions = actions.child(pill_btn(
            "rb-merge-toggle".into(),
            t("review.merge_pr"),
            ok_fg.opacity(0.22),
            ok_fg,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                {
                    st.merge_panel_open = !merge_open;
                }
                cx.notify();
            }),
        ));
    }

    actions =
        actions.child(pill_btn("rb-open-web".into(), t("review.open_web"), widget_bg, fg, move |_, _, _| {
            let _ = open_url(&web_url);
        }));

    if pr.state != PullRequestState::Merged {
        let close = pr.state == PullRequestState::Open;
        actions = actions.child(pill_btn(
            "rb-toggle-state".into(),
            if close { t("review.close_pr") } else { t("review.reopen_pr") },
            widget_bg,
            if close { err_fg } else { ok_fg },
            cx.listener(move |this, _, _, cx| this.toggle_pull_request_state_async(num, close, cx)),
        ));
    }

    actions
}

pub(super) fn render_testing_bar(
    app: &PathFinderApp,
    state: &ReviewBoardState,
    local_branch: &str,
    p: &crate::foundation::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let ret_branch = state.return_branch.clone();
    let pr_b = local_branch.to_string();
    let mut testing_bar = div()
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(ok_fg.opacity(0.12))
        .border_1()
        .border_color(ok_fg.opacity(0.5))
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(8.0))
        .child(pf_icon(PathfinderIcon::Branch, 12.0, ok_fg))
        .child(
            div().text_xs().text_color(fg).child(cat.tf("review.testing_on_branch", &[("branch", local_branch)])),
        )
        .child(pill_btn(
            "rb-open-wt".into(),
            t("review.open_working_tree"),
            widget_bg,
            fg,
            cx.listener(|this, _, _, cx| {
                this.close_special_view(cx);
                this.set_perspective(Perspective::WorkingTree, cx);
            }),
        ))
        .child(pill_btn(
            "rb-open-term".into(),
            t("menu.tools.terminal"),
            widget_bg,
            fg,
            cx.listener(|this, _, _, cx| this.open_in_terminal(cx)),
        ));

    if let Some(back) = ret_branch {
        let label = cat.tf("review.switch_back_cleanup", &[("branch", &back)]);
        testing_bar = testing_bar.child(pill_btn(
            "rb-cleanup-local".into(),
            label,
            widget_bg,
            err_fg,
            cx.listener(move |this, _, _, cx| {
                this.cleanup_pr_test_branch_async(pr_b.clone(), back.clone(), cx);
            }),
        ));
    }
    testing_bar
}

pub(super) fn render_merge_panel(
    app: &PathFinderApp,
    state: &ReviewBoardState,
    pr: &PullRequestSummary,
    p: &crate::foundation::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let num = pr.number;
    let del_on = state.delete_remote_branch;

    div()
        .id("rb-merge-panel")
        .debug_selector(|| "rb-merge-panel".to_string())
        .p(px(10.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.editor_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.0))
                .child(toggle_pill_btn(
                    "rb-m-merge".into(),
                    t("review.merge_commit"),
                    state.merge_method == MergePullRequestMethod::Merge,
                    p,
                    cx.listener(|this, _, _, cx| this.set_review_merge_method(MergePullRequestMethod::Merge, cx)),
                ))
                .child(toggle_pill_btn(
                    "rb-m-squash".into(),
                    t("review.merge_squash"),
                    state.merge_method == MergePullRequestMethod::Squash,
                    p,
                    cx.listener(|this, _, _, cx| this.set_review_merge_method(MergePullRequestMethod::Squash, cx)),
                ))
                .child(toggle_pill_btn(
                    "rb-m-rebase".into(),
                    t("review.merge_rebase"),
                    state.merge_method == MergePullRequestMethod::Rebase,
                    p,
                    cx.listener(|this, _, _, cx| this.set_review_merge_method(MergePullRequestMethod::Rebase, cx)),
                )),
        )
        .child(Input::new(&app.review_ui.merge_title_input).small())
        .when(!pr.is_fork, |el| {
            el.child(toggle_pill_btn(
                "rb-m-del-branch".into(),
                t("review.delete_remote_branch"),
                del_on,
                p,
                cx.listener(move |this, _, _, cx| {
                    if let Some(tab) = this.active_tab_mut()
                        && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                    {
                        st.delete_remote_branch = !del_on;
                    }
                    cx.notify();
                }),
            ))
        })
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(pill_btn(
                    "rb-merge-cancel".into(),
                    t("common.cancel"),
                    widget_bg,
                    muted,
                    cx.listener(|this, _, _, cx| {
                        if let Some(tab) = this.active_tab_mut()
                            && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                        {
                            st.merge_panel_open = false;
                        }
                        cx.notify();
                    }),
                ))
                .child(pill_btn(
                    "rb-merge-confirm".into(),
                    t("review.confirm_merge"),
                    ok_fg,
                    accent_fg,
                    cx.listener(move |this, _, w, cx| this.merge_pull_request_async(num, w, cx)),
                )),
        )
}
