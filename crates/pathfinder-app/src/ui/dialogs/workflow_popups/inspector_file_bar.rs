use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_file_action_bar(
    hash: &str,
    fp: String,
    file_idx: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let h_cmp = hash.to_string();
    let p_cmp = fp.clone();
    let h_rb = hash.to_string();
    let p_rb = fp.clone();
    let h_sv = hash.to_string();
    let p_sv = fp.clone();
    let h_bl = hash.to_string();
    let p_bl = fp.clone();
    let p_fh = fp.clone();

    div()
        .px(px(8.0))
        .py(px(4.0))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .text_xs()
        .child(
            div()
                .font_family("Consolas")
                .text_color(muted)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(fp),
        )
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .flex_shrink_0()
                .child(
                    div()
                        .id("ci-file-compare")
                        .debug_selector(|| "ci-file-compare".to_string())
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(btn_bg)
                        .cursor_pointer()
                        .text_color(accent)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_commit_file_compare(
                                h_cmp.clone(),
                                p_cmp.clone(),
                                file_idx,
                                cx,
                            );
                        }))
                        .child(t("compare.btn")),
                )
                .child(
                    div()
                        .id("ci-file-rb")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(btn_bg)
                        .cursor_pointer()
                        .text_color(accent)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            this.rollback_file_to_commit(h_rb.clone(), p_rb.clone(), cx);
                        }))
                        .child(t("commit_file.rollback")),
                )
                .child(
                    div()
                        .id("ci-file-save")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(btn_bg)
                        .cursor_pointer()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, w, cx| {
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
                        }))
                        .child(t("commit_file.save_as")),
                )
                .child(
                    div()
                        .id("ci-file-blm")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(btn_bg)
                        .cursor_pointer()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.detail_windows.enabled {
                                this.modal = ActiveModal::None;
                            }
                            this.detail_windows.focus_special_view = true;
                            this.open_blame(Some(p_bl.clone()), Some(h_bl.clone()), cx);
                        }))
                        .child(t("toolbar.blame")),
                )
                .child(
                    div()
                        .id("ci-file-hist")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(btn_bg)
                        .cursor_pointer()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.detail_windows.enabled {
                                this.modal = ActiveModal::None;
                            }
                            this.detail_windows.focus_special_view = true;
                            this.open_file_history(Some(p_fh.clone()), cx);
                        }))
                        .child(t("files.log_btn")),
                ),
        )
}
