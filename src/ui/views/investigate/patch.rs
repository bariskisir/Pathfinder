use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::InvestigateEntry;
use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

pub(super) fn render_patch_pane(
    selected_entry: Option<InvestigateEntry>,
    query_path: String,
    patch_scroll: ScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let add_fg = color_to_hsla(p.git_added);
    let del_fg = color_to_hsla(p.git_deleted);
    let hunk_fg = color_to_hsla(p.accent_blue);
    let widget_bg = color_to_hsla(p.widget_bg);

    let mut right_pane = div().size_full().bg(color_to_hsla(p.editor_bg)).flex().flex_col().overflow_hidden();

    if let Some(entry) = selected_entry {
        let path_for_blame = query_path.clone();
        let path_for_hist = query_path;
        let sha_for_blame = entry.hash.clone();
        let sha_for_inspect = entry.hash.clone();
        let header = div()
            .flex_shrink_0()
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
                    .child(format!("{} — {} ({})", entry.short_hash, entry.subject, entry.author)),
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
                            widget_bg,
                            fg,
                            cx.listener(move |this, _, _, cx| {
                                this.open_blame(Some(path_for_blame.clone()), Some(sha_for_blame.clone()), cx);
                            }),
                        ))
                        .child(pill_btn(
                            "inv-hist".into(),
                            t("menu.query.file_history"),
                            widget_bg,
                            fg,
                            cx.listener(move |this, _, _, cx| {
                                this.open_file_history(Some(path_for_hist.clone()), cx);
                            }),
                        ))
                    })
                    .child(pill_btn(
                        "inv-inspect".into(),
                        t("ctx.commit.inspect"),
                        widget_bg,
                        fg,
                        cx.listener(move |this, _, _, cx| {
                            this.inspect_commit_popup(sha_for_inspect.clone(), cx);
                        }),
                    )),
            );

        let mut lines_box = div()
            .id("inv-patch-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&patch_scroll)
            .p(px(10.0))
            .pr(px(14.0))
            .text_xs()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.special_view_focus = SplitFocusArea::Code;
                    this.focus_special_view_root(w, cx);
                }),
            );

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
            lines_box = lines_box.child(div().flex_shrink_0().text_color(color).child(line.to_string()));
        }

        right_pane = right_pane.child(header).child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .child(lines_box)
                .vertical_scrollbar(&patch_scroll),
        );
    } else {
        right_pane = right_pane.child(div().p(px(16.0)).text_xs().text_color(muted).child(t("investigate.empty")));
    }

    right_pane
}
