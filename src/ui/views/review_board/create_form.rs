use super::create_picker::{collect_branch_choices, collect_repo_choices, render_choice_dropdown};
use crate::assets::PathfinderIcon;
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState, ReviewBranchPickerKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, toggle_pill_btn};
use crate::ui::widgets::modal_field;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px};

pub(super) fn render_create_pr_form(
    app: &mut PathFinderApp,
    state: &ReviewBoardState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let warn_fg = color_to_hsla(p.warning_fg);
    let draft_on = state.create_pr_draft;

    let repo_choices = collect_repo_choices(state);
    let src_repo = if state.create_pr_source_repo.is_empty() {
        repo_choices.first().map(|(v, _)| v.clone()).unwrap_or_default()
    } else {
        state.create_pr_source_repo.clone()
    };
    let dst_repo = if state.create_pr_target_repo.is_empty() {
        repo_choices.first().map(|(v, _)| v.clone()).unwrap_or_default()
    } else {
        state.create_pr_target_repo.clone()
    };
    let src_repo_disp = repo_choices
        .iter()
        .find(|(v, _)| v.eq_ignore_ascii_case(&src_repo))
        .map(|(_, d)| d.clone())
        .unwrap_or_else(|| src_repo.clone());
    let dst_repo_disp = repo_choices
        .iter()
        .find(|(v, _)| v.eq_ignore_ascii_case(&dst_repo))
        .map(|(_, d)| d.clone())
        .unwrap_or_else(|| dst_repo.clone());

    let src_branches = collect_branch_choices(app, state, &src_repo, true);
    let dst_branches = collect_branch_choices(app, state, &dst_repo, false);
    let scroll = app.review_ui.branch_picker_scroll.clone();
    let src_branch = state.create_pr_source.clone();
    let dst_branch = state.create_pr_target.clone();
    let same_target =
        src_repo.eq_ignore_ascii_case(&dst_repo) && !src_branch.is_empty() && src_branch == dst_branch;
    let src_full = if src_repo.is_empty() { src_branch.clone() } else { format!("{src_repo}:{src_branch}") };
    let dst_full = if dst_repo.is_empty() { dst_branch.clone() } else { format!("{dst_repo}:{dst_branch}") };
    let direction_text = if same_target {
        t("review.create_same_branch_error")
    } else {
        cat.tf("review.create_direction_summary", &[("source", &src_full), ("target", &dst_full)])
    };

    let src_panel = div()
        .flex_1()
        .min_w(px(0.0))
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.editor_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("review.create_source_heading")),
        )
        .child(render_choice_dropdown(
            "rb-create-src-repo-btn",
            "rb-src-repo-opt",
            ReviewBranchPickerKind::SourceRepo,
            PathfinderIcon::GitHub,
            t("review.create_repo_label"),
            src_repo,
            src_repo_disp,
            t("review.no_remote"),
            state.create_pr_picker == Some(ReviewBranchPickerKind::SourceRepo),
            &repo_choices,
            &scroll,
            &p,
            cx,
        ))
        .child(render_choice_dropdown(
            "rb-create-src-btn",
            "rb-src-opt",
            ReviewBranchPickerKind::SourceBranch,
            PathfinderIcon::Branch,
            t("review.create_branch_label"),
            src_branch,
            state.create_pr_source.clone(),
            t("review.no_branches_available"),
            state.create_pr_picker == Some(ReviewBranchPickerKind::SourceBranch),
            &src_branches,
            &scroll,
            &p,
            cx,
        ));

    let dst_panel = div()
        .flex_1()
        .min_w(px(0.0))
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.editor_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("review.create_target_heading")),
        )
        .child(render_choice_dropdown(
            "rb-create-dst-repo-btn",
            "rb-dst-repo-opt",
            ReviewBranchPickerKind::TargetRepo,
            PathfinderIcon::GitHub,
            t("review.create_repo_label"),
            dst_repo,
            dst_repo_disp,
            t("review.no_remote"),
            state.create_pr_picker == Some(ReviewBranchPickerKind::TargetRepo),
            &repo_choices,
            &scroll,
            &p,
            cx,
        ))
        .child(render_choice_dropdown(
            "rb-create-dst-btn",
            "rb-dst-opt",
            ReviewBranchPickerKind::TargetBranch,
            PathfinderIcon::Branch,
            t("review.create_branch_label"),
            dst_branch,
            state.create_pr_target.clone(),
            t("review.no_branches_available"),
            state.create_pr_picker == Some(ReviewBranchPickerKind::TargetBranch),
            &dst_branches,
            &scroll,
            &p,
            cx,
        ));

    let branch_card = div()
        .p(px(10.0))
        .rounded(px(5.0))
        .bg(side_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(8.0))
                .child(src_panel)
                .child(
                    div().pt(px(44.0)).flex_shrink_0().child(
                        div()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(10.0))
                            .bg(accent.opacity(0.18))
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(accent)
                            .child("→"),
                    ),
                )
                .child(dst_panel),
        )
        .child(
            div()
                .id("rb-create-direction")
                .debug_selector(|| "rb-create-direction".to_string())
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.editor_bg))
                .text_xs()
                .text_color(if same_target { warn_fg } else { accent })
                .child(direction_text),
        );

    div()
        .id("rb-create-form")
        .debug_selector(|| "rb-create-form".to_string())
        .size_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(fg).child(t("menu.review.create_pr")))
        .child(modal_field(t("review.pr_title_label"), &app.modal_input_1, muted))
        .child(branch_card)
        .child(div().flex().items_center().gap(px(8.0)).child(toggle_pill_btn(
            "rb-create-draft".into(),
            t("review.draft_badge"),
            draft_on,
            &p,
            cx.listener(move |this, _, _, cx| {
                if let Some(tab) = this.active_tab_mut()
                    && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                {
                    st.create_pr_draft = !draft_on;
                }
                cx.notify();
            }),
        )))
        .child(
            div()
                .flex_1()
                .min_h(px(100.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(div().text_xs().text_color(muted).child(t("review.pr_body_label")))
                .child(
                    div()
                        .flex_1()
                        .min_h(px(80.0))
                        .child(Textarea::new(&app.review_ui.pr_body_input).small().h_full()),
                ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(pill_btn(
                    "rb-create-cancel".into(),
                    t("common.cancel"),
                    widget_bg,
                    muted,
                    cx.listener(|this, _, w, cx| this.toggle_review_create_mode(false, w, cx)),
                ))
                .child(pill_btn(
                    "rb-create-submit".into(),
                    t("review.submit_pr"),
                    accent,
                    accent_fg,
                    cx.listener(|this, _, w, cx| this.create_pull_request_async(w, cx)),
                )),
        )
}
