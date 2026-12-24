use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_subject_inline;
use crate::ui::widgets::secondary_btn;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px, relative,
};

pub(super) fn render(app: &PathFinderApp, cx: &mut Context<PathFinderApp>) -> Option<AnyElement> {
    let tab = app.active_tab()?;
    let comparison = tab.journal_comparison.as_ref()?;
    let palette = &app.palette;
    let fg = color_to_hsla(palette.editor_fg);
    let border = color_to_hsla(palette.border);
    let muted = color_to_hsla(palette.muted_fg);
    let hover = color_to_hsla(palette.list_hover_bg);
    let selected_bg = color_to_hsla(palette.list_active_selection_bg);
    let selected_fg = color_to_hsla(palette.list_active_selection_fg);
    let title = app.tf("journal.comparison_branch", &[("branch", &comparison.name)]);

    let mut list = div()
        .id(SharedString::from(format!("journal-comparison-{}", comparison.full_ref)))
        .min_h_0()
        .flex_1()
        .overflow_y_scrollbar()
        .flex()
        .flex_col();

    if comparison.commits.is_empty() {
        let key = if comparison.loading { "common.loading" } else { "journal.empty" };
        list = list.child(div().px(px(8.0)).text_xs().text_color(muted).child(app.t(key).to_string()));
    }

    for (index, commit) in comparison.commits.iter().enumerate() {
        let hash = commit.hash.clone();
        let context_hash = hash.clone();
        let short_hash = commit.short_hash.clone();
        let subject = commit.subject.clone();
        let selected = tab.is_commit_selected(&commit.hash);
        list = list.child(
            div()
                .id(SharedString::from(format!("journal-comparison-{index}")))
                .debug_selector(move || format!("journal-comparison-{index}"))
                .h(px(24.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(8.0))
                .cursor_pointer()
                .bg(if selected { selected_bg } else { gpui_kit::transparent_black() })
                .hover(move |row| row.bg(if selected { selected_bg } else { hover }))
                .text_xs()
                .text_color(if selected { selected_fg } else { fg })
                .on_click(cx.listener(move |app, evt: &ClickEvent, window, cx| {
                    app.focus_pane(FocusedPane::Journal, window, cx);
                    if evt.click_count() >= 2 {
                        app.inspect_commit_popup(hash.clone(), cx);
                    } else {
                        app.select_commit_single(hash.clone(), cx);
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |app, evt: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        app.handle_commit_row_right_click(
                            context_hash.clone(),
                            short_hash.clone(),
                            subject.clone(),
                            FocusedPane::Journal,
                            evt.position,
                            window,
                            cx,
                        );
                    }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(format_subject_inline(&commit.subject)),
                )
                .child(div().flex_shrink_0().text_color(muted).child(commit.short_hash.clone())),
        );
    }

    Some(
        div()
            .debug_selector(|| "journal-comparison".to_string())
            .w_full()
            .h(relative(0.5))
            .max_h(px(208.0))
            .min_h_0()
            .flex_shrink_0()
            .border_t_1()
            .border_color(border)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_between()
                    .px(px(8.0))
                    .gap(px(6.0))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(title),
                    )
                    .child(secondary_btn(
                        "journal-close-comparison",
                        app.t("common.close").to_string(),
                        palette,
                        cx,
                        Box::new(|app, _, cx| app.clear_journal_comparison(cx)),
                    )),
            )
            .child(list)
            .into_any_element(),
    )
}
