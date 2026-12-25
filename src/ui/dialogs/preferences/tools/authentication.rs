use super::*;

pub(crate) fn render_git_executable(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);
    let avail = app.git_installation.is_available();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.git_path_heading"), p))
        .child(modal_field(t("prefs.git_path_override"), &app.pref_git_path_input, muted))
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
                            async move |this: gpui_kit::WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                                let file = cx
                                    .background_executor()
                                    .spawn(async move {
                                        rfd::FileDialog::new().set_title("Select Git Executable").pick_file()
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
        .child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .border_1()
                .border_color(color_to_hsla(p.border))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(if avail { ok_fg } else { err_fg })
                                .child(if avail { "✓" } else { "✕" }),
                        )
                        .child(div().text_color(muted).child(t("prefs.git_version_label")))
                        .child(div().child(app.git_version.clone())),
                )
                .child(div().text_color(muted).child(app.runner.git_executable().display().to_string())),
        )
        .child(pref_section_heading(t("prefs.git_identity_heading"), p))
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
        .into_any_element()
}

pub(crate) fn render_authentication(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_authentication"), p))
        .child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .border_1()
                .border_color(color_to_hsla(p.border))
                .text_color(muted)
                .child(t("prefs.auth_ssh_hint")),
        )
        .child(div().flex().items_center().gap(px(8.0)).child(secondary_btn(
            "pr-auth-github",
            t("menu.review.configure"),
            p,
            cx,
            Box::new(|a, w, cx| {
                a.open_review_configure_modal(crate::review::ReviewProviderKind::GitHub, w, cx);
            }),
        )))
        .into_any_element()
}
