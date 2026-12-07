use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_compact_file_actions(
    chash: String,
    cpath: String,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let h_rb = chash.clone();
    let p_rb = cpath.clone();
    let h_sv = chash.clone();
    let p_sv = cpath.clone();
    let h_bl = chash;
    let p_bl = cpath.clone();
    let p_fh = cpath;

    let act_btn = |id: &'static str, label: String, color: gpui_kit::Hsla| {
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(4.0))
            .py(px(1.5))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_size(rems(0.6875))
            .text_color(color)
            .whitespace_nowrap()
            .hover(move |s| s.bg(hover))
            .child(label)
    };

    div()
        .flex()
        .items_center()
        .gap(px(3.0))
        .flex_shrink_0()
        .child(
            act_btn(
                "lg-cf-rollback",
                cat.t("commit_file.rollback").to_string(),
                accent,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.rollback_file_to_commit(h_rb.clone(), p_rb.clone(), cx);
            })),
        )
        .child(
            act_btn(
                "lg-cf-save-as",
                cat.t("commit_file.save_as").to_string(),
                fg,
            )
            .on_click(cx.listener(move |this, _, w, cx| {
                let default_dest = this
                    .active_tab()
                    .map(|tab| {
                        tab.repo
                            .root()
                            .join(format!("{p_sv}.export"))
                            .to_string_lossy()
                            .into_owned()
                    })
                    .unwrap_or_else(|| p_sv.clone());
                this.open_modal_with_defaults(
                    ActiveModal::SaveCommitFileAs {
                        hash: h_sv.clone(),
                        path: p_sv.clone(),
                    },
                    ("Destination", &default_dest),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            })),
        )
        .child(
            act_btn("lg-cf-blame", cat.t("toolbar.blame").to_string(), fg).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.open_blame(Some(p_bl.clone()), Some(h_bl.clone()), cx);
                },
            )),
        )
        .child(
            act_btn("lg-cf-history", cat.t("files.log_btn").to_string(), fg).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.open_file_history(Some(p_fh.clone()), cx);
                },
            )),
        )
        .into_any_element()
}
