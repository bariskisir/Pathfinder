use crate::state::{BLAME_FILE_ROW_HEIGHT, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, size,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use std::rc::Rc;

pub(super) fn render_blame_sidebar(
    app: &PathFinderApp,
    current_path: &str,
    tracked_files: &Rc<Vec<String>>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let sb_bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let file_filter = app
        .blame_file_filter_input
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let filtered_files: Vec<String> = tracked_files
        .iter()
        .filter(|f| file_filter.is_empty() || f.to_lowercase().contains(&file_filter))
        .cloned()
        .collect();
    let filtered_count = filtered_files.len();
    let filtered_files_rc = Rc::new(filtered_files);
    let current_path_for_list = current_path.to_string();
    let files_scroll_handle = app.blame_files_scroll_handle.clone();

    let files_body: gpui_kit::AnyElement = if filtered_count == 0 {
        div()
            .flex_1()
            .p(px(10.0))
            .text_xs()
            .text_color(muted)
            .child(cat.t("files.empty").to_string())
            .into_any_element()
    } else {
        let f_sizes = Rc::new(vec![
            size(px(0.0), px(BLAME_FILE_ROW_HEIGHT));
            filtered_count
        ]);
        let files_vlist = v_virtual_list(
            cx.entity().clone(),
            "blame-files-vlist",
            f_sizes,
            move |this, range, _window, cx| {
                let p = this.palette.clone();
                let fg = color_to_hsla(p.sidebar_fg);
                let sel_bg = color_to_hsla(p.list_active_selection_bg);
                let sel_fg = color_to_hsla(p.list_active_selection_fg);
                let hover = color_to_hsla(p.list_hover_bg);

                let end = range.end.min(filtered_files_rc.len());
                let mut out = Vec::with_capacity(end.saturating_sub(range.start));
                for (idx, fpath) in filtered_files_rc
                    .iter()
                    .enumerate()
                    .take(end)
                    .skip(range.start)
                {
                    let is_active = *fpath == current_path_for_list;
                    let fpath_click = fpath.clone();
                    out.push(
                        div()
                            .id(SharedString::from(format!("bl-file-{idx}")))
                            .h(px(BLAME_FILE_ROW_HEIGHT))
                            .w_full()
                            .pl(px(8.0))
                            .pr(px(14.0))
                            .rounded(px(3.0))
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .text_xs()
                            .bg(if is_active {
                                sel_bg
                            } else {
                                gpui_kit::transparent_black()
                            })
                            .text_color(if is_active { sel_fg } else { fg })
                            .hover(move |s| if is_active { s.bg(sel_bg) } else { s.bg(hover) })
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.special_view_focus = SplitFocusArea::List;
                                this.focus_special_view_root(w, cx);
                                this.open_blame(Some(fpath_click.clone()), None, cx);
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(fpath.clone()),
                            ),
                    );
                }
                out
            },
        )
        .track_scroll(&files_scroll_handle);

        div()
            .id("blame-files-container")
            .relative()
            .flex_1()
            .w_full()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.special_view_focus = SplitFocusArea::List;
                    this.focus_special_view_root(w, cx);
                }),
            )
            .child(files_vlist)
            .vertical_scrollbar(&files_scroll_handle)
            .into_any_element()
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(sb_bg)
        .border_r_1()
        .border_color(border)
        .child(
            div()
                .h(px(26.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .justify_between()
                .bg(color_to_hsla(p.widget_bg))
                .border_b_1()
                .border_color(border)
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(color_to_hsla(p.sidebar_fg))
                .child(format!(
                    "{} ({})",
                    cat.t("blame.tracked_files"),
                    tracked_files.len()
                )),
        )
        .child(
            div()
                .px(px(6.0))
                .py(px(5.0))
                .border_b_1()
                .border_color(border)
                .child(Input::new(&app.blame_file_filter_input).small()),
        )
        .child(files_body)
}
