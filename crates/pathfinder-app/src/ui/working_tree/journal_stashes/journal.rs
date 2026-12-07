use crate::state::{FocusedPane, JOURNAL_ROW_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_subject_inline;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Pixels, SharedString, Size, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::RefKind;
use std::rc::Rc;

/// Virtualized infinite-scroll Journal commit list:
/// - Mini single-lane connector (orange dot/line for unpushed, hollow circle for pushed)
/// - Crisp ref pills (`▶ master`, `origin`, `‹ v0.4.0`)
/// - Full commit subject inline without commit IDs, author initials, or dates
pub(super) fn render_journal_list(
    row_sizes: Rc<Vec<Size<Pixels>>>,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);

    if row_sizes.is_empty() {
        return div()
            .flex_1()
            .w_full()
            .p(px(10.0))
            .text_xs()
            .text_color(muted)
            .child(cat.t("journal.empty").to_string())
            .into_any_element();
    }

    let vlist = v_virtual_list(
        cx.entity(),
        "journal-vlist",
        row_sizes,
        move |this, range, _window, cx| {
            let p = this.palette.clone();
            let bg = color_to_hsla(p.editor_bg);
            let fg = color_to_hsla(p.editor_fg);
            let border = color_to_hsla(p.border);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let unpushed_col = color_to_hsla(p.warning_fg);

            let Some((journal, selected_commit, selected_commits, should_load_more)) =
                this.active_tab().map(|tab| {
                    let total = tab.journal.len();
                    let end = range.end.min(total);
                    let trigger = total > 0
                        && end + 4 >= total
                        && tab.journal_has_more
                        && !tab.journal_loading_more;
                    (
                        tab.journal.clone(),
                        tab.selected_commit_hash.clone(),
                        tab.selected_commit_hashes.clone(),
                        trigger,
                    )
                })
            else {
                return Vec::new();
            };

            if should_load_more {
                this.load_more_journal_commits(cx);
            }

            let total_rows = journal.len();
            let end = range.end.min(total_rows);
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, row) in journal.iter().enumerate().take(end).skip(range.start) {
                let c = &row.commit;
                let is_sel = selected_commits.iter().any(|h| h == &c.hash)
                    || selected_commit.as_deref() == Some(c.hash.as_str());
                let hash_click = c.hash.clone();
                let hash_ctx = c.hash.clone();
                let short_ctx = c.short_hash.clone();
                let subj_ctx = c.subject.clone();
                let lane_color = if c.unpushed {
                    unpushed_col
                } else {
                    color_to_hsla(p.graph_lanes[row.color_idx % p.graph_lanes.len()])
                };

                let has_above = idx > 0;
                let has_below = idx + 1 < total_rows;

                // Mini single-lane vertical connector + dot
                let lane_cell = div()
                    .relative()
                    .w(px(18.0))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(has_above, |el| {
                        el.child(
                            div()
                                .absolute()
                                .top_0()
                                .h(px(JOURNAL_ROW_HEIGHT * 0.5))
                                .left(px(8.0))
                                .w(px(2.0))
                                .bg(lane_color),
                        )
                    })
                    .when(has_below, |el| {
                        el.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .h(px(JOURNAL_ROW_HEIGHT * 0.5))
                                .left(px(8.0))
                                .w(px(2.0))
                                .bg(lane_color),
                        )
                    })
                    .child(if c.unpushed {
                        div()
                            .relative()
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded(px(4.0))
                            .bg(unpushed_col)
                    } else {
                        div()
                            .relative()
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded(px(4.0))
                            .bg(if is_sel { sel_bg } else { bg })
                            .border_2()
                            .border_color(lane_color)
                    });

                // Inline ref pills (`▶ master`, `origin`, `< v0.4.0`)
                let mut ref_pills = div().flex().items_center().gap(px(4.0)).flex_shrink_0();
                for r in &c.refs {
                    match r.kind {
                        RefKind::Head | RefKind::LocalBranch => {
                            let pill_bg = color_to_hsla(p.graph_ref_local);
                            ref_pills = ref_pills.child(
                                div()
                                    .px(px(5.0))
                                    .py(px(0.5))
                                    .rounded(px(3.0))
                                    .bg(pill_bg)
                                    .text_color(gpui_kit::white())
                                    .text_size(rems(0.6875))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .whitespace_nowrap()
                                    .child(if r.is_current {
                                        format!("▶ {}", r.name)
                                    } else {
                                        r.name.clone()
                                    }),
                            );
                        }
                        RefKind::RemoteBranch => {
                            let rem_col = color_to_hsla(p.graph_ref_remote);
                            let mut rem_bg = rem_col;
                            rem_bg.a = 0.18;
                            ref_pills = ref_pills.child(
                                div()
                                    .px(px(5.0))
                                    .py(px(0.5))
                                    .rounded(px(3.0))
                                    .bg(rem_bg)
                                    .border_1()
                                    .border_color(rem_col)
                                    .text_color(if is_sel { sel_fg } else { fg })
                                    .text_size(rems(0.6875))
                                    .whitespace_nowrap()
                                    .child(r.name.clone()),
                            );
                        }
                        RefKind::Tag => {
                            let tag_col = color_to_hsla(p.graph_ref_base);
                            let mut tag_bg = tag_col;
                            tag_bg.a = 0.22;
                            ref_pills = ref_pills.child(
                                div()
                                    .px(px(5.0))
                                    .py(px(0.5))
                                    .rounded(px(3.0))
                                    .bg(tag_bg)
                                    .border_1()
                                    .border_color(tag_col)
                                    .text_color(if is_sel { sel_fg } else { tag_col })
                                    .text_size(rems(0.6875))
                                    .whitespace_nowrap()
                                    .child(format!("‹ {}", r.name)),
                            );
                        }
                    }
                }

                out.push(
                    div()
                        .id(SharedString::from(format!("jrn-{idx}")))
                        .debug_selector(move || format!("jrn-{idx}"))
                        .h(px(JOURNAL_ROW_HEIGHT))
                        .w_full()
                        .pl(px(6.0))
                        .pr(px(14.0))
                        .border_b_1()
                        .border_color(border.opacity(0.45))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .text_xs()
                        .bg(if is_sel { sel_bg } else { bg })
                        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                            this.handle_commit_row_click(
                                hash_click.clone(),
                                FocusedPane::Journal,
                                evt,
                                w,
                                cx,
                            );
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.handle_commit_row_right_click(
                                    hash_ctx.clone(),
                                    short_ctx.clone(),
                                    subj_ctx.clone(),
                                    FocusedPane::Journal,
                                    evt.position,
                                    w,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .h_full()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .overflow_hidden()
                                .child(lane_cell)
                                .when(!c.refs.is_empty(), |el| el.child(ref_pills))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .text_color(if is_sel { sel_fg } else { fg })
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(format_subject_inline(&c.subject)),
                                ),
                        )
                        .into_any_element(),
                );
            }
            out
        },
    )
    .track_scroll(&scroll_handle);

    div()
        .id("rl-journal-scroll")
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Journal, w, cx)),
        )
        .child(vlist)
        .vertical_scrollbar(&scroll_handle)
        .into_any_element()
}
