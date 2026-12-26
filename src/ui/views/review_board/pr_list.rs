use super::pr_list_nav::{hex_color_tint, render_pagination_bar, render_search_bar};
use crate::assets::PathfinderIcon;
use crate::review::{PullRequestState, pr_local_branch_name};
use crate::state::{PathFinderApp, ReviewBoardState, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_loading_panel;
use crate::ui::widgets::pf_icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

pub(super) fn render_pr_list(
    app: &mut PathFinderApp,
    state: &ReviewBoardState,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let side_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);
    let accent = color_to_hsla(p.accent_blue);
    let widget_bg = color_to_hsla(p.widget_bg);

    let query = app.review_ui.search_input.read(cx).value().trim().to_ascii_lowercase();
    let filtered: Vec<_> = state
        .pull_requests
        .iter()
        .filter(|pr| {
            query.is_empty()
                || pr.title.to_ascii_lowercase().contains(&query)
                || pr.author.to_ascii_lowercase().contains(&query)
                || pr.source_branch.to_ascii_lowercase().contains(&query)
                || format!("#{}", pr.number).contains(&query)
        })
        .collect();

    let local_branches: Vec<(String, bool)> = app
        .active_tab()
        .map(|tab| tab.branches.iter().filter(|b| !b.is_remote).map(|b| (b.name.clone(), b.is_current)).collect())
        .unwrap_or_default();

    let scroll = app.review_ui.list_scroll.clone();
    let list_area: gpui_kit::AnyElement = if state.loading {
        render_loading_panel("rb-list-loading", t("busy.review_sync"), &p)
    } else if let Some(err) = &state.error {
        div()
            .p(px(10.0))
            .child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(color_to_hsla(p.warning_bg))
                    .text_xs()
                    .text_color(color_to_hsla(p.warning_fg))
                    .child(err.clone()),
            )
            .into_any_element()
    } else if filtered.is_empty() {
        div().p(px(12.0)).text_xs().text_color(muted).child(t("review.empty_prs")).into_any_element()
    } else {
        let mut rows = div()
            .id("rb-pr-list-scroll")
            .debug_selector(|| "rb-pr-list-scroll".to_string())
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .p(px(6.0))
            .pr(px(12.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.special_view_focus = SplitFocusArea::List;
                    this.focus_special_view_root(w, cx);
                }),
            );

        for pr in filtered {
            let num = pr.number;
            let active = state.selected_number == Some(num) && !state.creating_pr;
            let row_fg = if active { sel_fg } else { fg };
            let sub_fg = if active { sel_fg.opacity(0.85) } else { muted };
            let local_test_branch = pr_local_branch_name(&pr.author, &pr.source_branch);
            let checked_out_here =
                !pr.source_branch.is_empty() && local_branches.iter().any(|(n, c)| *c && n == &local_test_branch);
            let exists_locally =
                !pr.source_branch.is_empty() && local_branches.iter().any(|(n, _)| n == &local_test_branch);

            let badge_col = if pr.draft {
                muted
            } else {
                match pr.state {
                    PullRequestState::Open => ok_fg,
                    PullRequestState::Merged => accent,
                    PullRequestState::Closed | PullRequestState::All => err_fg,
                }
            };

            let branch_text = if pr.source_branch.is_empty() {
                t(pr.state.i18n_key())
            } else {
                format!("{} -> {}", pr.source_branch, pr.target_branch)
            };

            let mut item_col = div()
                .id(SharedString::from(format!("rb-pr-{num}")))
                .debug_selector(move || format!("rb-pr-{num}"))
                .flex_shrink_0()
                .w_full()
                .px(px(8.0))
                .py(px(7.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .bg(if active { sel_bg } else { gpui_kit::transparent_black() })
                .hover(move |s| if active { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.special_view_focus = SplitFocusArea::List;
                    this.focus_special_view_root(w, cx);
                    this.select_review_pull_request(num, cx);
                }))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(pf_icon(PathfinderIcon::GitPullRequest, 13.0, badge_col))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(row_fg)
                                .child(pr.title.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(5.0))
                        .text_xs()
                        .text_color(sub_fg)
                        .child(format!("#{num} · {}", pr.author))
                        .when(pr.draft, |el| {
                            el.child(
                                div()
                                    .px(px(4.0))
                                    .py(px(1.0))
                                    .rounded(px(3.0))
                                    .bg(widget_bg)
                                    .text_color(muted)
                                    .child(t("review.draft_badge")),
                            )
                        })
                        .when(checked_out_here || exists_locally, |el| {
                            el.child(
                                div()
                                    .px(px(4.0))
                                    .py(px(1.0))
                                    .rounded(px(3.0))
                                    .bg(if checked_out_here { ok_fg.opacity(0.2) } else { widget_bg })
                                    .text_color(if checked_out_here { ok_fg } else { accent })
                                    .child(if checked_out_here {
                                        t("review.checked_out_badge")
                                    } else {
                                        "pr/*".to_string()
                                    }),
                            )
                        }),
                )
                .child(div().text_xs().text_color(sub_fg).child(branch_text));

            if !pr.labels.is_empty() {
                let mut labels_row = div().flex().items_center().flex_wrap().gap(px(4.0));
                for lbl in pr.labels.iter().take(4) {
                    let chip_bg = hex_color_tint(&lbl.color).unwrap_or(widget_bg);
                    labels_row = labels_row.child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(chip_bg)
                            .border_1()
                            .border_color(border)
                            .text_color(row_fg)
                            .text_xs()
                            .child(lbl.name.clone()),
                    );
                }
                item_col = item_col.child(labels_row);
            }

            rows = rows.child(item_col);
        }

        div()
            .id("rb-pr-list-wrap")
            .relative()
            .size_full()
            .overflow_hidden()
            .child(rows)
            .vertical_scrollbar(&scroll)
            .into_any_element()
    };

    div()
        .size_full()
        .bg(side_bg)
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(render_search_bar(app, &p, &cat, cx))
        .child(div().flex_1().min_h(px(0.0)).w_full().overflow_hidden().child(list_area))
        .child(render_pagination_bar(state, &p, &cat, cx))
}
