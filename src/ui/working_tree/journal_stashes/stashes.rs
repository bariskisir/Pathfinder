use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::StashEntry;
use crate::state::{ContextMenuTarget, FocusedPane, JOURNAL_ROW_HEIGHT, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_git_iso_date;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems, size,
};
use std::rc::Rc;

pub(super) fn render_stashes_list(
    stashes: Rc<Vec<StashEntry>>,
    scroll_handle: VirtualListScrollHandle,
    previewing_stash: Option<String>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);

    if stashes.is_empty() {
        return div()
            .id("rl-scroll")
            .debug_selector(|| "rl-scroll".to_string())
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .bg(bg)
            .p(px(10.0))
            .text_xs()
            .text_color(muted)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Journal, w, cx)),
            )
            .child(cat.t("stashes.empty").to_string())
            .into_any_element();
    }

    let row_sizes = Rc::new(vec![size(px(0.0), px(JOURNAL_ROW_HEIGHT)); stashes.len()]);
    let vlist = v_virtual_list(cx.entity(), "stashes-vlist", row_sizes, move |this, range, _window, cx| {
        let p = this.palette.clone();
        let bg = color_to_hsla(p.editor_bg);
        let fg = color_to_hsla(p.editor_fg);
        let muted = color_to_hsla(p.muted_fg);
        let border = color_to_hsla(p.border);
        let sel_bg = color_to_hsla(p.list_active_selection_bg);
        let sel_fg = color_to_hsla(p.list_active_selection_fg);
        let hover = color_to_hsla(p.list_hover_bg);
        let dot_color = color_to_hsla(p.warning_fg);
        let date_fmt = this.settings.date_format.clone();
        let time_fmt = this.settings.time_format.clone();
        let verbose_dates = this.settings.verbose_dates;
        let current_preview =
            this.active_tab().and_then(|t| t.previewing_stash.clone()).or_else(|| previewing_stash.clone());

        let end = range.end.min(stashes.len());
        let mut out = Vec::with_capacity(end.saturating_sub(range.start));
        for (idx, st) in stashes.iter().enumerate().take(end).skip(range.start) {
            let is_st_sel = current_preview.as_deref() == Some(st.selector.as_str());
            let s_click = st.selector.clone();
            let m_click = st.message.clone();
            let s_ctx = st.selector.clone();
            let m_ctx = st.message.clone();
            let tip = if st.branch_hint.is_empty() {
                st.selector.clone()
            } else {
                format!("{} ({})", st.selector, st.branch_hint)
            };
            let branch_badge = (!st.branch_hint.is_empty()).then(|| st.branch_hint.clone());
            let date_str = format_git_iso_date(&st.date, &date_fmt, &time_fmt, verbose_dates);

            out.push(
                div()
                    .id(SharedString::from(format!("st-{idx}")))
                    .debug_selector(move || format!("st-{idx}"))
                    .h(px(JOURNAL_ROW_HEIGHT))
                    .w_full()
                    .pl(px(10.0))
                    .pr(px(14.0))
                    .border_b_1()
                    .border_color(border.opacity(0.45))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .text_xs()
                    .bg(if is_st_sel { sel_bg } else { bg })
                    .hover(move |s| if is_st_sel { s.bg(sel_bg) } else { s.bg(hover) })
                    .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                    .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                        this.focus_pane(FocusedPane::Journal, w, cx);
                        if evt.click_count() >= 2 {
                            this.inspect_stash_popup(s_click.clone(), m_click.clone(), cx);
                        } else {
                            this.select_stash(&s_click, cx);
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            this.focus_pane(FocusedPane::Journal, w, cx);
                            this.open_context_menu(
                                ContextMenuTarget::Stash { selector: s_ctx.clone(), message: m_ctx.clone() },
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
                            .gap(px(6.0))
                            .overflow_hidden()
                            .child(div().w(px(8.0)).h(px(8.0)).rounded(px(4.0)).flex_shrink_0().bg(dot_color))
                            .when_some(branch_badge, |el, br| {
                                let mut pill_bg = dot_color;
                                pill_bg.a = 0.18;
                                el.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(0.5))
                                        .rounded(px(3.0))
                                        .bg(pill_bg)
                                        .text_size(rems(0.6875))
                                        .text_color(if is_st_sel { sel_fg } else { dot_color })
                                        .whitespace_nowrap()
                                        .child(br),
                                )
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_color(if is_st_sel { sel_fg } else { fg })
                                    .child(st.message.clone()),
                            ),
                    )
                    .when(!date_str.is_empty(), |el| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .text_size(rems(0.6875))
                                .text_color(if is_st_sel { sel_fg } else { muted })
                                .whitespace_nowrap()
                                .child(date_str),
                        )
                    }),
            );
        }
        out
    })
    .track_scroll(&scroll_handle);

    div()
        .id("rl-scroll")
        .debug_selector(|| "rl-scroll".to_string())
        .relative()
        .flex_1()
        .min_h(px(0.0))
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
