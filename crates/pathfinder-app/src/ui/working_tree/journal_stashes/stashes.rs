use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::StashEntry;

pub(super) fn append_stash_rows<E: ParentElement>(
    mut body: E,
    stashes: &[StashEntry],
    previewing_stash: Option<&str>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> E {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    if stashes.is_empty() {
        return body.child(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(cat.t("stashes.empty").to_string()),
        );
    }

    let clear_all_lbl = cat.t("ctx.stash.clear_all").to_string();
    body = body.child(
        div().px(px(6.0)).py(px(2.0)).flex().justify_end().child(
            div()
                .id("st-clear-all")
                .cursor_pointer()
                .text_xs()
                .text_color(color_to_hsla(p.error_fg))
                .on_click(cx.listener(|this, _, _, cx| this.clear_all_stashes(cx)))
                .child(clear_all_lbl),
        ),
    );

    for (idx, st) in stashes.iter().enumerate() {
        let is_st_sel = previewing_stash == Some(st.selector.as_str());
        let s_click = st.selector.clone();
        let m_click = st.message.clone();
        let s_ctx = st.selector.clone();
        let m_ctx = st.message.clone();

        body = body.child(
            div()
                .id(SharedString::from(format!("st-{idx}")))
                .debug_selector(move || format!("st-{idx}"))
                .px(px(6.0))
                .py(px(4.0))
                .rounded(px(3.0))
                .border_b_1()
                .border_color(border)
                .cursor_pointer()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .text_xs()
                .bg(if is_st_sel {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .hover(move |s| if is_st_sel { s.bg(sel_bg) } else { s.bg(hover) })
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
                            ContextMenuTarget::Stash {
                                selector: s_ctx.clone(),
                                message: m_ctx.clone(),
                            },
                            evt.position,
                            cx,
                        );
                    }),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_st_sel { sel_fg } else { fg })
                        .child(st.message.clone()),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_st_sel { sel_fg } else { muted })
                        .child(format!("{} ({})", st.selector, st.branch_hint)),
                ),
        );
    }

    body
}
