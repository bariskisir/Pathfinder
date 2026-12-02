use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::CommitFileChange;

pub(super) fn render_files_list(
    hash: &str,
    files: &[CommitFileChange],
    selected_file_idx: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut flist = div()
        .id("ci-files")
        .w(px(280.0))
        .flex_shrink_0()
        .h_full()
        .overflow_y_scrollbar()
        .pr(px(6.0))
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(2.0));
    const MAX_RENDERED_FILES: usize = 500;
    for (i, f) in files.iter().take(MAX_RENDERED_FILES).enumerate() {
        let on = i == selected_file_idx;
        let h_sel = hash.to_string();
        flist = flist.child(
            div()
                .id(SharedString::from(format!("ci-f-{i}")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .bg(if on {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if on { sel_fg } else { fg })
                .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.modal = ActiveModal::CommitInspector {
                        hash: h_sel.clone(),
                        selected_file_idx: i,
                    };
                    this.select_commit_file_async(i, cx);
                }))
                .child(
                    div()
                        .w(px(14.0))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(if on { sel_fg } else { accent })
                        .child(f.status.short_badge()),
                )
                .child(f.path.clone()),
        );
    }
    if files.len() > MAX_RENDERED_FILES {
        let shown_s = MAX_RENDERED_FILES.to_string();
        let total_s = files.len().to_string();
        flist = flist.child(
            div()
                .px(px(6.0))
                .py(px(4.0))
                .text_xs()
                .text_color(muted)
                .child(cat.tf(
                    "log.files_truncated",
                    &[("shown", &shown_s), ("total", &total_s)],
                )),
        );
    }
    flist
}
