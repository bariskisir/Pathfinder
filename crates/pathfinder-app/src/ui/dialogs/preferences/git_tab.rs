use super::git_pull_push::render_pull_push_defaults;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    AppContext, Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    div()
        .id("prefs-git-body")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.git_identity_heading")),
        )
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(div().flex_1().child(modal_field(
                    t("prefs.git_user_name"),
                    &app.pref_git_name_input,
                    muted,
                )))
                .child(div().flex_1().child(modal_field(
                    t("prefs.git_user_email"),
                    &app.pref_git_email_input,
                    muted,
                ))),
        )
        .child(div().flex().justify_end().child(primary_btn(
            "pr-git-id-save",
            t("prefs.save_identity"),
            p,
            cx,
            Box::new(|a, _, cx| a.save_global_git_identity(cx)),
        )))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.git_path_heading")),
        )
        .child(div().text_color(muted).child(format!(
            "{} · {}",
            app.git_version,
            app.runner.git_executable().display()
        )))
        .child(modal_field(
            t("prefs.git_path_override"),
            &app.pref_git_path_input,
            muted,
        ))
        .child(
            div()
                .flex()
                .gap(px(8.0))
                .child(secondary_btn(
                    "pr-git-browse",
                    t("common.browse"),
                    p,
                    cx,
                    Box::new(|_, w, cx| {
                        let wh = w.window_handle();
                        cx.spawn(
                            async move |this: gpui_kit::WeakEntity<PathFinderApp>,
                                        cx: &mut gpui_kit::AsyncApp| {
                                let file = cx
                                    .background_executor()
                                    .spawn(async move {
                                        rfd::FileDialog::new()
                                            .set_title("Select Git Executable")
                                            .pick_file()
                                    })
                                    .await;
                                if let Some(f) = file {
                                    let s = f.to_string_lossy().into_owned();
                                    let _ = cx.update_window(wh, |_, window, cx| {
                                        let _ = this.update(cx, |app, cx| {
                                            app.pref_git_path_input
                                                .update(cx, |inp, cx| inp.set_value(s, window, cx));
                                        });
                                    });
                                }
                            },
                        )
                        .detach();
                    }),
                ))
                .child(primary_btn(
                    "pr-git-apply",
                    t("common.recheck"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        let raw = a.pref_git_path_input.read(cx).value().to_string();
                        let custom = (!raw.trim().is_empty()).then(|| PathBuf::from(raw));
                        a.recheck_system_git(custom, cx);
                    }),
                )),
        )
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(render_pull_push_defaults(app, p, cx))
        .into_any_element()
}
