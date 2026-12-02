use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_selected_file_actions(
    chash: String,
    cpath: String,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let wbg = color_to_hsla(p.widget_bg);

    let h_rb = chash.clone();
    let p_rb = cpath.clone();
    let h_sv = chash.clone();
    let p_sv = cpath.clone();
    let h_bl = chash;
    let p_bl = cpath.clone();
    let p_fh = cpath.clone();

    div()
        .h(px(28.0))
        .w_full()
        .px(px(8.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .text_xs()
        .child(
            div()
                .font_family("Consolas")
                .text_color(fg)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cpath),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .child(pill_btn(
                    "lg-cf-rollback".into(),
                    cat.t("commit_file.rollback").to_string(),
                    wbg,
                    accent,
                    cx.listener(move |this, _, _, cx| {
                        this.rollback_file_to_commit(h_rb.clone(), p_rb.clone(), cx);
                    }),
                ))
                .child(pill_btn(
                    "lg-cf-save-as".into(),
                    cat.t("commit_file.save_as").to_string(),
                    wbg,
                    fg,
                    cx.listener(move |this, _, w, cx| {
                        let default_dest = this
                            .active_tab()
                            .map(|tab| {
                                tab.repo
                                    .root()
                                    .join(format!("{}.export", p_sv))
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
                    }),
                ))
                .child(pill_btn(
                    "lg-cf-blame".into(),
                    cat.t("toolbar.blame").to_string(),
                    wbg,
                    fg,
                    cx.listener(move |this, _, _, cx| {
                        this.open_blame(Some(p_bl.clone()), Some(h_bl.clone()), cx);
                    }),
                ))
                .child(pill_btn(
                    "lg-cf-history".into(),
                    cat.t("files.log_btn").to_string(),
                    wbg,
                    fg,
                    cx.listener(move |this, _, _, cx| {
                        this.open_file_history(Some(p_fh.clone()), cx);
                    }),
                )),
        )
}
