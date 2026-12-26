mod patch;

use crate::git::{InvestigateEntry, InvestigateMode, InvestigateQuery};
use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header, toggle_pill_btn};
use crate::ui::widgets::primary_btn;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{
    Sizable,
    input::Input,
    resizable::{h_resizable, resizable_panel},
};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

pub fn render_investigate_view(
    app: &mut PathFinderApp,
    query: InvestigateQuery,
    entries: Vec<InvestigateEntry>,
    selected_idx: Option<usize>,
    error: Option<String>,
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

    let actions = pill_btn(
        "inv-close".into(),
        t("common.close"),
        color_to_hsla(p.widget_bg),
        muted,
        cx.listener(|this, _, _, cx| this.close_special_view(cx)),
    )
    .into_any_element();

    let mode_bar = div()
        .flex_shrink_0()
        .px(px(10.0))
        .py(px(6.0))
        .bg(side_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .children(
            [
                ("inv-mode-lines", "investigate.mode_lines", InvestigateMode::LineRange),
                ("inv-mode-symbol", "investigate.mode_symbol", InvestigateMode::Symbol),
                ("inv-mode-text", "investigate.mode_text", InvestigateMode::Text),
                ("inv-mode-regex", "investigate.mode_regex", InvestigateMode::Regex),
            ]
            .into_iter()
            .map(|(id, label, mode)| {
                toggle_pill_btn(
                    id.into(),
                    t(label),
                    query.mode == mode,
                    &p,
                    cx.listener(move |this, _, w, cx| this.set_investigate_mode(mode, w, cx)),
                )
            }),
        )
        .child(
            div()
                .w(px(220.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(div().text_xs().text_color(muted).child(t("field.file_path")))
                .child(div().flex_1().child(Input::new(&app.modal_input_1).small())),
        )
        .child(
            div()
                .w(px(if query.mode == InvestigateMode::LineRange { 120.0 } else { 200.0 }))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(div().text_xs().text_color(muted).child(match query.mode {
                    InvestigateMode::LineRange => t("investigate.start_line"),
                    InvestigateMode::Symbol => t("investigate.symbol"),
                    InvestigateMode::Text | InvestigateMode::Regex => t("investigate.pattern"),
                }))
                .child(div().flex_1().child(Input::new(&app.modal_input_2).small())),
        )
        .when(query.mode == InvestigateMode::LineRange, |el| {
            el.child(
                div()
                    .w(px(110.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(div().text_xs().text_color(muted).child(t("investigate.end_line")))
                    .child(div().flex_1().child(Input::new(&app.modal_input_3).small())),
            )
        })
        .child(primary_btn(
            "inv-run",
            t("investigate.run"),
            &p,
            cx,
            Box::new(|a, _, cx| a.run_investigate_query(cx)),
        ));

    let list_scroll = app.fh_list_scroll.clone();
    let mut left_list = div()
        .id("inv-commits-scroll")
        .debug_selector(|| "inv-commits-scroll".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&list_scroll)
        .bg(side_bg)
        .p(px(6.0))
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.special_view_focus = SplitFocusArea::List;
                this.focus_special_view_root(w, cx);
            }),
        );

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
    } else if entries.is_empty() {
        left_list = left_list.child(div().p(px(8.0)).text_xs().text_color(muted).child(t("investigate.empty")));
    } else {
        for (idx, entry) in entries.iter().enumerate() {
            let is_sel = selected_idx == Some(idx);
            let date_short = entry.date_iso.get(..10).unwrap_or(&entry.date_iso);
            left_list = left_list.child(
                div()
                    .id(SharedString::from(format!("inv-row-{idx}")))
                    .debug_selector(move || format!("inv-row-{idx}"))
                    .flex_shrink_0()
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .text_xs()
                    .bg(if is_sel { sel_bg } else { gpui_kit::transparent_black() })
                    .text_color(if is_sel { sel_fg } else { fg })
                    .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.special_view_focus = SplitFocusArea::List;
                        this.focus_special_view_root(w, cx);
                        this.select_investigate_entry(idx, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(
                                div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(entry.short_hash.clone()),
                            )
                            .child(
                                div()
                                    .text_color(if is_sel { sel_fg } else { muted })
                                    .child(date_short.to_string()),
                            ),
                    )
                    .child(div().overflow_hidden().whitespace_nowrap().child(entry.subject.clone()))
                    .child(div().text_color(if is_sel { sel_fg } else { muted }).child(entry.author.clone())),
            );
        }
    }

    let selected_entry = selected_idx.and_then(|idx| entries.get(idx)).cloned();
    let patch_scroll = app.error_dialog_scroll_handle.clone();
    let right_pane = patch::render_patch_pane(selected_entry, query.path, patch_scroll, &p, &cat, cx);

    div()
        .size_full()
        .bg(color_to_hsla(p.editor_bg))
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(special_header(t("view.investigate_title"), &p, actions))
        .child(mode_bar)
        .child(
            div().flex_1().min_h(px(0.0)).w_full().overflow_hidden().child(
                h_resizable("inv-split")
                    .child(
                        resizable_panel().size(px(320.0)).child(
                            div()
                                .id("inv-commits-wrap")
                                .relative()
                                .size_full()
                                .overflow_hidden()
                                .child(left_list)
                                .vertical_scrollbar(&list_scroll),
                        ),
                    )
                    .child(resizable_panel().child(right_pane)),
            ),
        )
}
