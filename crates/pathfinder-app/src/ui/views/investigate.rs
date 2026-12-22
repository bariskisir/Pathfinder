use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header, toggle_pill_btn};
use crate::ui::widgets::primary_btn;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_git::{InvestigateEntry, InvestigateMode, InvestigateQuery};

/// Renders the dedicated History Investigation (`git log -L` / `-S` / `-G`) special view.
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

    let bg = color_to_hsla(p.editor_bg);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let add_fg = color_to_hsla(p.git_added);
    let del_fg = color_to_hsla(p.git_deleted);
    let hunk_fg = color_to_hsla(p.accent_blue);

    let actions = pill_btn(
        "inv-close".into(),
        t("common.close"),
        color_to_hsla(p.widget_bg),
        muted,
        cx.listener(|this, _, _, cx| this.close_special_view(cx)),
    )
    .into_any_element();

    let mode = query.mode;
    let mode_bar = div()
        .px(px(10.0))
        .py(px(6.0))
        .bg(side_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(toggle_pill_btn(
            "inv-mode-lines".into(),
            t("investigate.mode_lines"),
            mode == InvestigateMode::LineRange,
            &p,
            cx.listener(|this, _, w, cx| {
                this.set_investigate_mode(InvestigateMode::LineRange, w, cx);
            }),
        ))
        .child(toggle_pill_btn(
            "inv-mode-symbol".into(),
            t("investigate.mode_symbol"),
            mode == InvestigateMode::Symbol,
            &p,
            cx.listener(|this, _, w, cx| {
                this.set_investigate_mode(InvestigateMode::Symbol, w, cx);
            }),
        ))
        .child(toggle_pill_btn(
            "inv-mode-text".into(),
            t("investigate.mode_text"),
            mode == InvestigateMode::Text,
            &p,
            cx.listener(|this, _, w, cx| {
                this.set_investigate_mode(InvestigateMode::Text, w, cx);
            }),
        ))
        .child(toggle_pill_btn(
            "inv-mode-regex".into(),
            t("investigate.mode_regex"),
            mode == InvestigateMode::Regex,
            &p,
            cx.listener(|this, _, w, cx| {
                this.set_investigate_mode(InvestigateMode::Regex, w, cx);
            }),
        ))
        .child(
            div()
                .w(px(220.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("field.file_path")),
                )
                .child(div().flex_1().child(Input::new(&app.modal_input_1).small())),
        )
        .child(
            div()
                .w(px(if mode == InvestigateMode::LineRange {
                    120.0
                } else {
                    200.0
                }))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(div().text_xs().text_color(muted).child(match mode {
                    InvestigateMode::LineRange => t("investigate.start_line"),
                    InvestigateMode::Symbol => t("investigate.symbol"),
                    InvestigateMode::Text | InvestigateMode::Regex => t("investigate.pattern"),
                }))
                .child(div().flex_1().child(Input::new(&app.modal_input_2).small())),
        )
        .when(mode == InvestigateMode::LineRange, |el| {
            el.child(
                div()
                    .w(px(110.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(t("investigate.end_line")),
                    )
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
    } else if entries.is_empty() {
        left_list = left_list.child(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(t("investigate.empty")),
        );
    } else {
        for (idx, entry) in entries.iter().enumerate() {
            let is_sel = selected_idx == Some(idx);
            let date_short = entry.date_iso.get(..10).unwrap_or(&entry.date_iso);
            left_list = left_list.child(
                div()
                    .id(SharedString::from(format!("inv-row-{idx}")))
                    .px(px(8.0))
                    .py(px(5.0))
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
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_investigate_entry(idx, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .child(entry.short_hash.clone()),
                            )
                            .child(div().text_color(muted).child(date_short.to_string())),
                    )
                    .child(
                        div()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(entry.subject.clone()),
                    )
                    .child(div().text_color(muted).child(entry.author.clone())),
            );
        }
    }

    let selected_entry = selected_idx.and_then(|idx| entries.get(idx)).cloned();
    let patch_scroll = app.error_dialog_scroll_handle.clone();
    let mut right_pane = div().size_full().bg(bg).flex().flex_col().overflow_hidden();

    if let Some(entry) = selected_entry {
        let path_for_blame = query.path.clone();
        let path_for_hist = query.path;
        let sha_for_blame = entry.hash.clone();
        let sha_for_inspect = entry.hash.clone();
        let header = div()
            .px(px(10.0))
            .py(px(6.0))
            .border_b_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .text_xs()
                    .text_color(fg)
                    .child(format!(
                        "{} — {} ({})",
                        entry.short_hash, entry.subject, entry.author
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .when(!path_for_blame.is_empty(), |el| {
                        el.child(pill_btn(
                            "inv-blame".into(),
                            t("toolbar.blame"),
                            color_to_hsla(p.widget_bg),
                            fg,
                            cx.listener(move |this, _, _, cx| {
                                this.open_blame(
                                    Some(path_for_blame.clone()),
                                    Some(sha_for_blame.clone()),
                                    cx,
                                );
                            }),
                        ))
                        .child(pill_btn(
                            "inv-hist".into(),
                            t("menu.query.file_history"),
                            color_to_hsla(p.widget_bg),
                            fg,
                            cx.listener(move |this, _, _, cx| {
                                this.open_file_history(Some(path_for_hist.clone()), cx);
                            }),
                        ))
                    })
                    .child(pill_btn(
                        "inv-inspect".into(),
                        t("ctx.commit.inspect"),
                        color_to_hsla(p.widget_bg),
                        fg,
                        cx.listener(move |this, _, _, cx| {
                            this.inspect_commit_popup(sha_for_inspect.clone(), cx);
                        }),
                    )),
            );

        let mut lines_box = div()
            .id("inv-patch-scroll")
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&patch_scroll)
            .p(px(10.0))
            .pr(px(14.0))
            .font_family("Consolas")
            .text_xs()
            .flex()
            .flex_col();

        for line in entry.patch.lines() {
            let color = if line.starts_with("@@") {
                hunk_fg
            } else if line.starts_with('+') && !line.starts_with("+++") {
                add_fg
            } else if line.starts_with('-') && !line.starts_with("---") {
                del_fg
            } else {
                fg
            };
            lines_box = lines_box.child(div().text_color(color).child(line.to_string()));
        }

        right_pane = right_pane.child(header).child(lines_box);
    } else {
        right_pane = right_pane.child(
            div()
                .p(px(16.0))
                .text_xs()
                .text_color(muted)
                .child(t("investigate.empty")),
        );
    }

    div()
        .size_full()
        .bg(bg)
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(special_header(t("view.investigate_title"), &p, actions))
        .child(mode_bar)
        .child(
            div().flex_1().overflow_hidden().child(
                h_resizable("inv-split")
                    .child(resizable_panel().size(px(320.0)).child(left_list))
                    .child(resizable_panel().child(right_pane)),
            ),
        )
}
