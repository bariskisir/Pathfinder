use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use crate::ui::working_tree::render_diff_body;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_git::{DiffScope, FileDiff};
use std::collections::HashSet;

/// Compare Two Refs / Branches / Commits diff explorer.
pub fn render_compare_view(
    app: &mut PathFinderApp,
    base_ref: String,
    target_ref: String,
    diffs: Vec<FileDiff>,
    selected_file_idx: usize,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.compare_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);

    let actions = pill_btn(
        "cmp-close".into(),
        app.t("common.close").to_string(),
        color_to_hsla(p.widget_bg),
        muted,
        cx.listener(|this, _, _, cx| this.close_special_view(cx)),
    )
    .into_any_element();

    let mut files_list = div()
        .id("cmp-files")
        .size_full()
        .overflow_y_scrollbar()
        .bg(color_to_hsla(p.sidebar_bg))
        .p(px(6.0))
        .flex()
        .flex_col()
        .gap(px(2.0));

    for (idx, d) in diffs.iter().enumerate() {
        let on = idx == selected_file_idx;
        files_list = files_list.child(
            div()
                .id(SharedString::from(format!("cmp-f-{idx}")))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .bg(if on {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if on { sel_fg } else { fg })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(tab) = this.active_tab_mut()
                        && let ActiveSpecialView::CompareDiff {
                            selected_file_idx, ..
                        } = &mut tab.special_view
                    {
                        *selected_file_idx = idx;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} (+{} -{})",
                    d.display_path(),
                    d.additions,
                    d.deletions
                )),
        );
    }

    let empty = HashSet::new();
    let diff_scroll = app
        .active_tab()
        .map(|t| t.commit_diff_scroll_handle.clone())
        .unwrap_or_else(gpui_kit::component::VirtualListScrollHandle::new);
    let diff_view = render_diff_body(
        diffs.get(selected_file_idx),
        &DiffScope::Range {
            base: base_ref.clone(),
            target: target_ref.clone(),
        },
        app.settings.diff_mode,
        &empty,
        &p,
        &cat,
        false,
        diff_scroll,
        cx,
    );

    let count_s = diffs.len().to_string();
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(
            format!(
                "{title}: {base_ref} .. {target_ref} ({})",
                cat.tf("common.files_count", &[("count", &count_s)])
            ),
            &p,
            actions,
        ))
        .child(
            div().flex_1().w_full().child(
                h_resizable("cmp-split")
                    .child(resizable_panel().size(px(280.0)).child(files_list))
                    .child(resizable_panel().child(diff_view)),
            ),
        )
}
