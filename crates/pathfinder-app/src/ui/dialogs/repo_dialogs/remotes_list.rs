use super::remotes::render_remote_info;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_remote_list(
    app: &mut PathFinderApp,
    editing_remote: Option<&str>,
    fetch_after_add: bool,
    cat: &Catalog,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);

    let remotes = app
        .active_tab()
        .map(|t| t.remotes.clone())
        .unwrap_or_default();
    let edit_lbl = t("common.edit");
    let copy_lbl = t("remotes.copy_url");
    let fetch_lbl = t("toolbar.fetch");
    let remove_lbl = t("common.remove");

    let mut rlist = div()
        .id("rem-list-scroll")
        .max_h(px(170.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(4.0));

    if remotes.is_empty() {
        return rlist.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .text_xs()
                .text_color(muted)
                .child(t("remotes.empty")),
        );
    }

    for (i, r) in remotes.into_iter().enumerate() {
        let is_editing = editing_remote == Some(r.name.as_str());
        let r_edit_name = r.name.clone();
        let r_edit_fetch = r.fetch_url.clone();
        let r_edit_push = if r.push_url != r.fetch_url {
            r.push_url.clone()
        } else {
            String::new()
        };
        let r_copy_url = r.fetch_url.clone();
        let r_fetch = r.name.clone();
        let r_rm = r.name.clone();

        rlist = rlist.child(
            div()
                .p(px(7.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(if is_editing { accent } else { border })
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .text_xs()
                .child(render_remote_info(r.name, r.fetch_url, r.push_url, p))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .flex_shrink_0()
                        .child(
                            div()
                                .id(SharedString::from(format!("edit-rem-{i}")))
                                .cursor_pointer()
                                .text_color(accent)
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.modal_input_1.update(cx, |s, cx| {
                                        s.set_value(r_edit_name.clone(), w, cx);
                                    });
                                    this.modal_input_2.update(cx, |s, cx| {
                                        s.set_value(r_edit_fetch.clone(), w, cx);
                                    });
                                    this.modal_input_3.update(cx, |s, cx| {
                                        s.set_value(r_edit_push.clone(), w, cx);
                                    });
                                    this.modal = ActiveModal::ManageRemotes {
                                        editing_remote: Some(r_edit_name.clone()),
                                        fetch_after_add,
                                        test_status: None,
                                    };
                                    cx.notify();
                                }))
                                .child(edit_lbl.clone()),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("copy-rem-{i}")))
                                .cursor_pointer()
                                .text_color(fg)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                        r_copy_url.clone(),
                                    ));
                                    let msg = this.tf("toast.copied", &[("value", &r_copy_url)]);
                                    this.notify_toast(ToastKind::Info, msg, cx);
                                }))
                                .child(copy_lbl.clone()),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("fetch-rem-{i}")))
                                .cursor_pointer()
                                .text_color(fg)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let prune = this.settings.fetch_prune;
                                    let tags = this.settings.fetch_tags;
                                    this.fetch_with_options(
                                        Some(r_fetch.clone()),
                                        false,
                                        prune,
                                        tags,
                                        cx,
                                    );
                                }))
                                .child(fetch_lbl.clone()),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("rm-rem-{i}")))
                                .cursor_pointer()
                                .text_color(err_fg)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let rn = r_rm.clone();
                                    let busy = this.tf("busy.removing_remote", &[("name", &rn)]);
                                    let ok = this.tf("toast.removed_remote", &[("name", &rn)]);
                                    this.run_async_git_op(
                                        busy,
                                        ok,
                                        move |repo| repo.remove_remote(&rn),
                                        cx,
                                    );
                                }))
                                .child(remove_lbl.clone()),
                        ),
                ),
        );
    }
    rlist
}
