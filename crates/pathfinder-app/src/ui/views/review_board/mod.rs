mod create_form;
mod detail;

use crate::assets::PathfinderIcon;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header, toggle_pill_btn};
use crate::ui::widgets::pf_icon;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_review::{
    PullRequestDetail, PullRequestState, PullRequestSummary, ReviewProviderKind, ReviewTarget,
};

pub(crate) struct ReviewBoardViewArgs {
    pub target: Option<ReviewTarget>,
    pub state_filter: PullRequestState,
    pub pull_requests: Vec<PullRequestSummary>,
    pub selected_number: Option<u64>,
    pub detail: Option<PullRequestDetail>,
    pub loading: bool,
    pub error: Option<String>,
    pub creating_pr: bool,
}

/// Renders the integrated Pull Request / Merge Request Review Board.
pub fn render_review_board_view(
    app: &mut PathFinderApp,
    args: ReviewBoardViewArgs,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let ReviewBoardViewArgs {
        target,
        state_filter,
        pull_requests,
        selected_number,
        detail,
        loading,
        error,
        creating_pr,
    } = args;

    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.editor_bg);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let actions = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(pill_btn(
            "rb-sync".into(),
            t("menu.review.sync"),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(|this, _, _, cx| this.sync_review_board(cx)),
        ))
        .child(pill_btn(
            "rb-new-pr".into(),
            t("menu.review.create_pr"),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, w, cx| this.toggle_review_create_mode(!creating_pr, w, cx)),
        ))
        .child(pill_btn(
            "rb-configure".into(),
            t("menu.review.configure"),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(|this, _, w, cx| this.open_review_configure_modal(w, cx)),
        ))
        .child(pill_btn(
            "rb-close".into(),
            t("common.close"),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let mut filter_bar = div()
        .px(px(10.0))
        .py(px(6.0))
        .bg(side_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0));

    let target_badge = if let Some(tgt) = &target {
        let icon = match tgt.provider {
            ReviewProviderKind::GitHub => PathfinderIcon::GitHub,
            ReviewProviderKind::GitLab => PathfinderIcon::GitLab,
        };
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_xs()
            .text_color(fg)
            .child(pf_icon(icon, 13.0, fg))
            .child(format!("{} · {}", tgt.host, tgt.project_path))
    } else {
        div()
            .text_xs()
            .text_color(muted)
            .child(t("review.no_remote"))
    };

    let mut state_pills = div().flex().items_center().gap(px(6.0));
    for st in PullRequestState::ALL {
        let id = SharedString::from(format!("rb-st-{}", st.label().to_ascii_lowercase()));
        state_pills = state_pills.child(toggle_pill_btn(
            id,
            st.label(),
            state_filter == st && !creating_pr,
            &p,
            cx.listener(move |this, _, _, cx| this.set_review_state_filter(st, cx)),
        ));
    }
    filter_bar = filter_bar.child(target_badge).child(state_pills);

    let list_scroll = app.fh_list_scroll.clone();
    let mut left_list = div()
        .id("rb-pr-list-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&list_scroll)
        .bg(side_bg)
        .p(px(6.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(3.0));

    if let Some(err_msg) = error {
        left_list = left_list.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.warning_bg))
                .text_xs()
                .text_color(color_to_hsla(p.warning_fg))
                .child(err_msg),
        );
    } else if loading && pull_requests.is_empty() {
        left_list = left_list.child(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(t("busy.review_sync")),
        );
    } else if pull_requests.is_empty() {
        left_list = left_list.child(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(t("review.empty_list")),
        );
    } else {
        for (idx, pr) in pull_requests.iter().enumerate() {
            let is_sel = selected_number == Some(pr.number);
            let num = pr.number;
            left_list = left_list.child(
                div()
                    .id(SharedString::from(format!("rb-pr-row-{idx}")))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .text_xs()
                    .bg(if is_sel {
                        sel_bg
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .text_color(if is_sel { sel_fg } else { fg })
                    .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                    .on_click(cx.listener(move |this, _, _, cx| this.select_review_pr(num, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .child(format!("#{}", pr.number)),
                            )
                            .when(pr.draft, |el| {
                                el.child(div().text_color(muted).child("Draft"))
                            }),
                    )
                    .child(
                        div()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(pr.title.clone()),
                    )
                    .child(
                        div()
                            .text_color(muted)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(format!(
                                "@{} · {} -> {}",
                                pr.author, pr.source_branch, pr.target_branch
                            )),
                    ),
            );
        }
    }

    let right_content = if creating_pr {
        create_form::render_create_pr_form(app, &p, cx).into_any_element()
    } else {
        detail::render_pr_detail_pane(app, detail, &p, cx).into_any_element()
    };

    div()
        .size_full()
        .bg(bg)
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(special_header(t("view.review_board_title"), &p, actions))
        .child(filter_bar)
        .child(
            div().flex_1().overflow_hidden().child(
                h_resizable("rb-split")
                    .child(resizable_panel().size(px(300.0)).child(left_list))
                    .child(resizable_panel().child(div().size_full().bg(bg).child(right_content))),
            ),
        )
}
