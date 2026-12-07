use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_squash_commits(
    app: &mut PathFinderApp,
    hash: String,
    short_hash: String,
    squash_to_head: bool,
    selected_hashes: Vec<String>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let is_multi = selected_hashes.len() >= 2;
    let count_s = selected_hashes.len().to_string();
    let title = if is_multi {
        cat.tf("dialog.squash_selected_title", &[("count", &count_s)])
    } else {
        cat.tf("dialog.squash_title", &[("hash", &short_hash)])
    };

    let h_mode1 = hash.clone();
    let sh_mode1 = short_hash.clone();
    let h_mode2 = hash.clone();
    let sh_mode2 = short_hash;
    let h_ok = hash;
    let sel_ok = selected_hashes;
    let mode_row = if is_multi {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(3.0))
            .bg(btn_bg)
            .text_xs()
            .text_color(muted)
            .child(cat.tf("ctx.commit.selected_count", &[("count", &count_s)]))
    } else {
        div()
            .flex()
            .gap(px(6.0))
            .child(
                div()
                    .id("sq-mode-parent")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_xs()
                    .bg(if !squash_to_head { accent } else { btn_bg })
                    .text_color(if !squash_to_head { accent_fg } else { muted })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.open_squash_commit_modal(
                            h_mode1.clone(),
                            sh_mode1.clone(),
                            false,
                            w,
                            cx,
                        );
                    }))
                    .child(t("squash.into_parent")),
            )
            .child(
                div()
                    .id("sq-mode-head")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_xs()
                    .bg(if squash_to_head { accent } else { btn_bg })
                    .text_color(if squash_to_head { accent_fg } else { muted })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.open_squash_commit_modal(
                            h_mode2.clone(),
                            sh_mode2.clone(),
                            true,
                            w,
                            cx,
                        );
                    }))
                    .child(t("squash.to_head")),
            )
    };
    (
        title,
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(mode_row)
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(t("squash.message_label")),
            )
            .child(
                div()
                    .h(px(160.0))
                    .child(Textarea::new(&app.code_editor_input).small().h_full()),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-squash-ok",
                        t("squash.execute_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let msg = a.code_editor_input.read(cx).value().to_string();
                            if sel_ok.len() >= 2 {
                                a.squash_selected_commits_async(sel_ok.clone(), msg, cx);
                            } else {
                                a.squash_commit_async(h_ok.clone(), squash_to_head, msg, cx);
                            }
                        }),
                    )),
            )
            .into_any_element(),
    )
}
