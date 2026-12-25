use super::{commits_checks_tab, conversation_tab, detail_actions, files_tab};
use crate::review::{PullRequestState, pr_local_branch_name};
use crate::state::{PathFinderApp, ReviewBoardState, ReviewDetailTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{render_loading_panel, toggle_pill_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};

pub(super) fn render_pr_detail(
    app: &mut PathFinderApp,
    state: &ReviewBoardState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    if state.detail_loading || (state.loading && state.detail.is_none()) {
        let preview = state.selected_number.and_then(|num| state.pull_requests.iter().find(|p| p.number == num));
        let loading_msg = if state.detail_loading { t("review.loading_pr_detail") } else { t("busy.review_sync") };
        let mut wrap = div().size_full().flex().flex_col();
        if let Some(pr) = preview {
            wrap = wrap.child(
                div()
                    .p(px(12.0))
                    .bg(card_bg)
                    .border_b_1()
                    .border_color(border)
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(format!("#{} {}", pr.number, pr.title)),
            );
        }
        return wrap.child(div().flex_1().min_h(px(0.0)).w_full().child(render_loading_panel(
            "rb-detail-loading",
            loading_msg,
            &p,
        )));
    }

    let Some(detail) = state.detail.clone() else {
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(muted)
            .child(t("review.select_pr"));
    };

    let pr = detail.summary.clone();
    let num = pr.number;
    let local_branch = pr_local_branch_name(&pr.author, &pr.source_branch);
    let cur_branch = app.active_tab().and_then(|tab| tab.status.branch.head_name.clone());
    let on_this_pr_branch = cur_branch.as_deref() == Some(local_branch.as_str());

    let state_col = if pr.draft {
        muted
    } else {
        match pr.state {
            PullRequestState::Open => ok_fg,
            PullRequestState::Merged => accent,
            PullRequestState::Closed | PullRequestState::All => err_fg,
        }
    };
    let state_text = if pr.draft { t("review.draft_badge") } else { t(pr.state.i18n_key()) };

    let merge_hint = if pr.state != PullRequestState::Open {
        None
    } else if let Some(mergeable) = detail.mergeable {
        if mergeable {
            Some((ok_fg, t("review.mergeable_clean")))
        } else {
            Some((err_fg, t("review.mergeable_conflicts")))
        }
    } else {
        Some((muted, t("review.mergeable_checking")))
    };

    let mut header = div()
        .p(px(12.0))
        .bg(card_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(state_col.opacity(0.18))
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(state_col)
                                .child(state_text),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_sm()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(format!("#{num} {}", pr.title)),
                        ),
                )
                .when_some(merge_hint, |el, (col, text)| {
                    el.child(
                        div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(col).child(text),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(format!("@{} : {} -> {}", pr.author, pr.source_branch, pr.target_branch))
                .child(format!("+{} -{}", detail.additions, detail.deletions))
                .child(format!("{}: {}", t("review.local_branch_label"), local_branch)),
        );

    if !pr.labels.is_empty() {
        let mut lrow = div().flex().items_center().flex_wrap().gap(px(4.0));
        for lbl in &pr.labels {
            let lbg = super::pr_list_nav::hex_color_tint(&lbl.color).unwrap_or(widget_bg);
            lrow = lrow.child(
                div()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .bg(lbg)
                    .border_1()
                    .border_color(border)
                    .text_xs()
                    .text_color(fg)
                    .child(lbl.name.clone()),
            );
        }
        header = header.child(lrow);
    }

    header = header.child(detail_actions::render_action_bar(app, state, &pr, on_this_pr_branch, &p, cx));

    if on_this_pr_branch {
        header = header.child(detail_actions::render_testing_bar(app, state, &local_branch, &p, cx));
    }
    if state.merge_panel_open && pr.state == PullRequestState::Open {
        header = header.child(detail_actions::render_merge_panel(app, state, &pr, &p, cx));
    }

    let tabs_bar = div()
        .px(px(12.0))
        .py(px(6.0))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(toggle_pill_btn(
            "rb-tab-conv".into(),
            cat.tf(
                "review.tab_conversation",
                &[("count", &(detail.comments.len() + detail.reviews.len()).to_string())],
            ),
            state.detail_tab == ReviewDetailTab::Conversation,
            &p,
            cx.listener(|this, _, _, cx| this.set_review_detail_tab(ReviewDetailTab::Conversation, cx)),
        ))
        .child(toggle_pill_btn(
            "rb-tab-files".into(),
            cat.tf("review.tab_files", &[("count", &detail.files.len().to_string())]),
            state.detail_tab == ReviewDetailTab::Files,
            &p,
            cx.listener(|this, _, _, cx| this.set_review_detail_tab(ReviewDetailTab::Files, cx)),
        ))
        .child(toggle_pill_btn(
            "rb-tab-commits".into(),
            cat.tf("review.tab_commits", &[("count", &detail.commits.len().to_string())]),
            state.detail_tab == ReviewDetailTab::Commits,
            &p,
            cx.listener(|this, _, _, cx| this.set_review_detail_tab(ReviewDetailTab::Commits, cx)),
        ))
        .child(toggle_pill_btn(
            "rb-tab-checks".into(),
            cat.tf("review.tab_checks", &[("count", &detail.checks.len().to_string())]),
            state.detail_tab == ReviewDetailTab::Checks,
            &p,
            cx.listener(|this, _, _, cx| this.set_review_detail_tab(ReviewDetailTab::Checks, cx)),
        ));

    let tab_body = match state.detail_tab {
        ReviewDetailTab::Conversation => conversation_tab::render(app, &detail, cx).into_any_element(),
        ReviewDetailTab::Files => files_tab::render(app, state, &detail, cx).into_any_element(),
        ReviewDetailTab::Commits => commits_checks_tab::render_commits(app, &detail).into_any_element(),
        ReviewDetailTab::Checks => commits_checks_tab::render_checks(app, &detail).into_any_element(),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(header)
        .child(tabs_bar)
        .child(div().flex_1().min_h(px(0.0)).w_full().overflow_hidden().child(tab_body))
}
