use crate::state::{ContextMenuTarget, FocusedPane, JOURNAL_ROW_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, SharedString, Size, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use std::rc::Rc;

/// Virtualized infinite-scroll Journal commit list.
/// Automatically loads the next page of commits off the UI thread as the user scrolls near the end.
pub(super) fn render_journal_list(
    row_sizes: Rc<Vec<Size<Pixels>>>,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);

    if row_sizes.is_empty() {
        return div()
            .flex_1()
            .w_full()
            .p(px(8.0))
            .text_xs()
            .text_color(muted)
            .child(cat.t("journal.empty").to_string())
            .into_any_element();
    }

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "journal-vlist",
        row_sizes,
        move |this, range, _window, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let border = color_to_hsla(p.border);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);

            let Some((journal, selected_commit, should_load_more)) = this.active_tab().map(|tab| {
                let total = tab.journal.len();
                let end = range.end.min(total);
                let trigger = total > 0
                    && end + 4 >= total
                    && tab.journal_has_more
                    && !tab.journal_loading_more;
                (
                    tab.journal.clone(),
                    tab.selected_commit_hash.clone(),
                    trigger,
                )
            }) else {
                return Vec::new();
            };

            if should_load_more {
                this.load_more_journal_commits(cx);
            }

            let end = range.end.min(journal.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, row) in journal.iter().enumerate().take(end).skip(range.start) {
                let c = &row.commit;
                let is_sel = selected_commit.as_deref() == Some(c.hash.as_str());
                let hash_click = c.hash.clone();
                let hash_ctx = c.hash.clone();
                let short_ctx = c.short_hash.clone();
                let subj_ctx = c.subject.clone();
                let lane_color = color_to_hsla(p.graph_lanes[row.color_idx % p.graph_lanes.len()]);

                out.push(
                    div()
                        .id(SharedString::from(format!("jrn-{idx}")))
                        .debug_selector(move || format!("jrn-{idx}"))
                        .h(px(JOURNAL_ROW_HEIGHT))
                        .w_full()
                        .pl(px(6.0))
                        .pr(px(14.0))
                        .rounded(px(3.0))
                        .border_b_1()
                        .border_color(border)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.0))
                        .text_xs()
                        .bg(if is_sel {
                            sel_bg
                        } else {
                            gpui_kit::transparent_black()
                        })
                        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                            this.focus_pane(FocusedPane::Journal, w, cx);
                            if evt.click_count() >= 2 {
                                this.inspect_commit_popup(hash_click.clone(), cx);
                            } else {
                                this.select_commit_in_active_tab(hash_click.clone(), cx);
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.focus_pane(FocusedPane::Journal, w, cx);
                                this.select_commit_in_active_tab(hash_ctx.clone(), cx);
                                this.open_context_menu(
                                    ContextMenuTarget::Commit {
                                        hash: hash_ctx.clone(),
                                        short_hash: short_ctx.clone(),
                                        subject: subj_ctx.clone(),
                                    },
                                    evt.position,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .overflow_hidden()
                                .child(div().text_color(lane_color).child("●"))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .text_color(if is_sel { sel_fg } else { fg })
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(c.subject.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_family("Consolas")
                                .text_color(if is_sel { sel_fg } else { muted })
                                .child(c.short_hash.clone()),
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
