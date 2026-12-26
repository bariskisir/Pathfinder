use crate::git::{DiffScope, FileDiff};
use crate::state::{ActiveSpecialView, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use crate::ui::working_tree::render_diff_body;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::v_virtual_list;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, point, px, size,
};
use std::collections::HashSet;
use std::rc::Rc;

const COMPARE_FILE_ROW_HEIGHT: f32 = 24.0;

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
    let side_bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);

    let actions = pill_btn(
        "cmp-close".into(),
        app.t("common.close").to_string(),
        color_to_hsla(p.widget_bg),
        muted,
        cx.listener(|this, _, _, cx| this.close_special_view(cx)),
    )
    .into_any_element();

    let cmp_scroll = app.cmp_files_scroll.clone();
    let count_s = diffs.len().to_string();
    let diffs_rc = Rc::new(diffs);
    let files_body: AnyElement = if diffs_rc.is_empty() {
        div()
            .size_full()
            .p(px(10.0))
            .text_xs()
            .text_color(muted)
            .child(cat.t("files.empty").to_string())
            .into_any_element()
    } else {
        let list_diffs = diffs_rc.clone();
        let row_sizes = Rc::new(vec![size(px(0.0), px(COMPARE_FILE_ROW_HEIGHT)); list_diffs.len()]);
        v_virtual_list(cx.entity(), "cmp-files-vlist", row_sizes, move |this, range, _window, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let cur_idx = this
                .active_tab()
                .and_then(|t| match &t.special_view {
                    ActiveSpecialView::CompareDiff { selected_file_idx, .. } => Some(*selected_file_idx),
                    _ => None,
                })
                .unwrap_or(selected_file_idx);
            let end = range.end.min(list_diffs.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (idx, d) in list_diffs.iter().enumerate().take(end).skip(range.start) {
                let on = idx == cur_idx;
                let tip = d.display_path().to_string();
                let label = format!("{} (+{} -{})", d.display_path(), d.additions, d.deletions);
                out.push(
                    div()
                        .id(SharedString::from(format!("cmp-f-{idx}")))
                        .debug_selector(move || format!("cmp-f-{idx}"))
                        .h(px(COMPARE_FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(8.0))
                        .pr(px(14.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .text_xs()
                        .bg(if on { sel_bg } else { gpui_kit::transparent_black() })
                        .text_color(if on { sel_fg } else { fg })
                        .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.special_view_focus = SplitFocusArea::List;
                            this.focus_special_view_root(w, cx);
                            if let Some(tab) = this.active_tab_mut() {
                                if let ActiveSpecialView::CompareDiff { selected_file_idx, .. } =
                                    &mut tab.special_view
                                {
                                    *selected_file_idx = idx;
                                }
                                tab.commit_diff_scroll_handle.base_handle().set_offset(point(px(0.0), px(0.0)));
                            }
                            cx.notify();
                        }))
                        .child(div().flex_1().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().child(label)),
                );
            }
            out
        })
        .track_scroll(&cmp_scroll)
        .into_any_element()
    };

    let empty = HashSet::new();
    let diff_scroll = app
        .active_tab()
        .map(|t| t.commit_diff_scroll_handle.clone())
        .unwrap_or_else(gpui_kit::component::VirtualListScrollHandle::new);
    let diff_view = render_diff_body(
        diffs_rc.get(selected_file_idx),
        &DiffScope::Range { base: base_ref.clone(), target: target_ref.clone() },
        app.settings.diff_mode,
        &empty,
        &p,
        &cat,
        false,
        diff_scroll,
        cx,
    );

    let diff_wrap = div()
        .id("cmp-diff-wrap")
        .size_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.special_view_focus = SplitFocusArea::Code;
                this.focus_special_view_root(w, cx);
            }),
        )
        .child(diff_view);

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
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
            div().flex_1().min_h(px(0.0)).w_full().overflow_hidden().child(
                h_resizable("cmp-split")
                    .child(
                        resizable_panel().size(px(280.0)).child(
                            div()
                                .id("cmp-files")
                                .debug_selector(|| "cmp-files".to_string())
                                .relative()
                                .size_full()
                                .min_h(px(0.0))
                                .overflow_hidden()
                                .bg(side_bg)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, w, cx| {
                                        this.special_view_focus = SplitFocusArea::List;
                                        this.focus_special_view_root(w, cx);
                                    }),
                                )
                                .child(files_body)
                                .vertical_scrollbar(&cmp_scroll),
                        ),
                    )
                    .child(resizable_panel().child(diff_wrap)),
            ),
        )
}
