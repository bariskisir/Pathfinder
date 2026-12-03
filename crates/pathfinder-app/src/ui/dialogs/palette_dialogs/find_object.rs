use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, secondary_btn};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    tracked_files: &[String],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);
    let badge_bg = color_to_hsla(p.widget_bg);

    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let mut results: Vec<(&'static str, String, String)> = Vec::new();

    if let Some(tab) = app.active_tab() {
        for b in tab.branches.iter() {
            if query.is_empty() || b.name.to_lowercase().contains(&query) {
                results.push(("branch", b.name.clone(), b.name.clone()));
            }
        }
        for tag in tab.tags.iter() {
            if query.is_empty() || tag.name.to_lowercase().contains(&query) {
                results.push(("tag", tag.name.clone(), tag.name.clone()));
            }
        }
        for row in tab.journal.iter().take(40) {
            let c = &row.commit;
            let disp = format!("{}  {}", c.short_hash, c.subject);
            if query.is_empty()
                || c.short_hash.to_lowercase().contains(&query)
                || c.subject.to_lowercase().contains(&query)
            {
                results.push(("commit", disp, c.hash.clone()));
            }
        }
    }
    for path in tracked_files {
        if results.len() >= 45 {
            break;
        }
        if query.is_empty() || path.to_lowercase().contains(&query) {
            results.push(("file", path.clone(), path.clone()));
        }
    }
    results.truncate(40);

    let mut list = div()
        .id("find-obj-list")
        .debug_selector(|| "find-obj-list".to_string())
        .w_full()
        .max_h(px(340.0))
        .overflow_y_scroll()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col();

    if results.is_empty() {
        list = list.child(
            div()
                .p(px(12.0))
                .text_xs()
                .text_color(muted)
                .child(t("palette.no_matches")),
        );
    } else {
        for (idx, (kind, display, value)) in results.into_iter().enumerate() {
            let badge = match kind {
                "branch" => t("palette.kind_branch"),
                "tag" => t("palette.kind_tag"),
                "commit" => t("palette.kind_commit"),
                _ => t("palette.kind_file"),
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("find-obj-{idx}")))
                    .debug_selector(move || format!("find-obj-{idx}"))
                    .w_full()
                    .h(px(27.0))
                    .px(px(8.0))
                    .border_b_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .text_xs()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_object_target(kind, value.clone(), cx);
                    }))
                    .child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(badge_bg)
                            .text_color(accent)
                            .child(badge),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(fg)
                            .child(display),
                    ),
            );
        }
    }

    (
        t("palette.object_title"),
        600.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("palette.object_filter"),
                &app.modal_input_1,
                muted,
            ))
            .child(list)
            .child(div().flex().justify_end().child(secondary_btn(
                "find-obj-close",
                t("common.close"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
