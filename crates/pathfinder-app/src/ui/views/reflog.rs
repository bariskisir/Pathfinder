use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_git::{ReflogEntry, ResetMode};

/// Reflog Recovery Explorer with one-click Checkout and Hard/Mixed Reset recovery.
pub fn render_reflog_view(
    app: &mut PathFinderApp,
    entries: Vec<ReflogEntry>,
    selected_idx: Option<usize>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.reflog_title").to_string();
    let checkout_lbl = cat.t("common.checkout").to_string();
    let reset_here_lbl = cat.t("reflog.reset_here").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);

    let actions = pill_btn(
        "rf-close".into(),
        app.t("common.close").to_string(),
        color_to_hsla(p.widget_bg),
        muted,
        cx.listener(|this, _, _, cx| this.close_special_view(cx)),
    )
    .into_any_element();

    let reflog_scroll = app.reflog_scroll.clone();
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let mut list = div()
        .id("reflog-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&reflog_scroll)
        .p(px(8.0))
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| this.focus_special_view_root(w, cx)),
        );

    for (idx, e) in entries.into_iter().enumerate() {
        let is_sel = selected_idx == Some(idx);
        let h_co = e.hash.clone();
        let h_rst = e.hash.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("rf-row-{idx}")))
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(if is_sel {
                    sel_bg
                } else {
                    color_to_hsla(p.sidebar_bg)
                })
                .border_1()
                .border_color(if is_sel { accent } else { border })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.focus_special_view_root(w, cx);
                    if let Some(tab) = this.active_tab_mut()
                        && let ActiveSpecialView::Reflog {
                            selected_idx: cur, ..
                        } = &mut tab.special_view
                    {
                        *cur = Some(idx);
                    }
                    cx.notify();
                }))
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_color(accent)
                                .child(e.selector),
                        )
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_color(muted)
                                .child(e.short_hash),
                        )
                        .child(
                            div()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(e.action),
                        )
                        .child(div().text_color(muted).child(e.message)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(pill_btn(
                            SharedString::from(format!("rf-co-{idx}")),
                            checkout_lbl.clone(),
                            color_to_hsla(p.widget_bg),
                            fg,
                            cx.listener(move |this, _, _, cx| this.checkout_ref(&h_co, cx)),
                        ))
                        .child(pill_btn(
                            SharedString::from(format!("rf-rst-{idx}")),
                            reset_here_lbl.clone(),
                            color_to_hsla(p.widget_bg),
                            color_to_hsla(p.warning_fg),
                            cx.listener(move |this, _, w, cx| {
                                this.open_modal_with_defaults(
                                    ActiveModal::ResetToRef {
                                        target: h_rst.clone(),
                                        mode: ResetMode::Mixed,
                                    },
                                    ("Target ref", &h_rst),
                                    ("", ""),
                                    ("", ""),
                                    w,
                                    cx,
                                );
                            }),
                        )),
                ),
        );
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(title, &p, actions))
        .child(
            div()
                .id("reflog-scroll-wrap")
                .relative()
                .flex_1()
                .w_full()
                .overflow_hidden()
                .child(list)
                .vertical_scrollbar(&reflog_scroll),
        )
}
