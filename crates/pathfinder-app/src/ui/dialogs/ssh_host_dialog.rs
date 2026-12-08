//! Modal dialog for confirming an unknown or changed SSH server host key fingerprint.

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{SshHostKeyStatus, SshHostVerificationPrompt};

pub fn render(
    app: &mut PathFinderApp,
    prompt: SshHostVerificationPrompt,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let field_bg = color_to_hsla(p.editor_bg);
    let warn_bg = color_to_hsla(p.status_bar_warning_bg);
    let warn_fg = color_to_hsla(p.status_bar_warning_fg);
    let info_badge_bg = color_to_hsla(p.gutter_added);
    let info_badge_fg = color_to_hsla(p.accent_blue_fg);
    let err_fg = color_to_hsla(p.error_fg);

    let is_changed = prompt.status == SshHostKeyStatus::Changed;
    let headline = if is_changed {
        cat.t("ssh.changed_headline").to_string()
    } else {
        cat.t("ssh.unknown_headline").to_string()
    };
    let body_msg = if is_changed {
        cat.t("ssh.changed_body").to_string()
    } else {
        cat.t("ssh.unknown_body").to_string()
    };

    let fingerprint_display = cat.tf(
        "ssh.fingerprint_with_type",
        &[
            ("fingerprint", &prompt.fingerprint),
            ("key_type", &prompt.key_type_display),
        ],
    );
    let known_hosts_display = cat.tf(
        "ssh.known_hosts_path_note",
        &[("path", &prompt.known_hosts_path.to_string_lossy())],
    );
    let copy_fp = prompt.fingerprint.clone();

    let badge = if is_changed {
        div()
            .id("ssh-host-badge-changed")
            .debug_selector(|| "ssh-host-badge-changed".to_string())
            .w(px(40.0))
            .h(px(40.0))
            .flex_shrink_0()
            .rounded(px(8.0))
            .bg(warn_bg)
            .text_color(warn_fg)
            .flex()
            .items_center()
            .justify_center()
            .text_xl()
            .font_weight(FontWeight::BOLD)
            .child("!")
    } else {
        div()
            .id("ssh-host-badge-unknown")
            .debug_selector(|| "ssh-host-badge-unknown".to_string())
            .w(px(40.0))
            .h(px(40.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(info_badge_bg)
            .text_color(info_badge_fg)
            .flex()
            .items_center()
            .justify_center()
            .text_xl()
            .font_weight(FontWeight::BOLD)
            .child("?")
    };

    let accept_prompt = prompt.clone();
    let footer = if is_changed {
        // Emphasize Reject as the safe primary action when a server's host key changed.
        div()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(
                div()
                    .id("ssh-host-accept")
                    .debug_selector(|| "ssh-host-accept".to_string())
                    .px(px(12.0))
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .bg(field_bg)
                    .border_1()
                    .border_color(err_fg)
                    .text_color(err_fg)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.accept_ssh_host_verification(accept_prompt.clone(), cx);
                    }))
                    .child(cat.t("ssh.accept").to_string()),
            )
            .child(primary_btn(
                "ssh-host-reject",
                cat.t("ssh.reject").to_string(),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.reject_ssh_host_verification(cx);
                }),
            ))
    } else {
        div()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(primary_btn(
                "ssh-host-accept",
                cat.t("ssh.accept").to_string(),
                p,
                cx,
                Box::new(move |a, _, cx| {
                    a.accept_ssh_host_verification(accept_prompt.clone(), cx);
                }),
            ))
            .child(secondary_btn(
                "ssh-host-reject",
                cat.t("ssh.reject").to_string(),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.reject_ssh_host_verification(cx);
                }),
            ))
    };

    (
        cat.t("ssh.verify_title").to_string(),
        560.0,
        div()
            .id("ssh-host-verify-dialog")
            .debug_selector(|| "ssh-host-verify-dialog".to_string())
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div().flex().items_start().gap(px(12.0)).child(badge).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if is_changed { err_fg } else { fg })
                                .child(headline),
                        )
                        .child(div().text_xs().text_color(muted).child(body_msg)),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .w(px(88.0))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(cat.t("ssh.server_label").to_string()),
                            )
                            .child(
                                div()
                                    .id("ssh-host-server-value")
                                    .debug_selector(|| "ssh-host-server-value".to_string())
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(4.0))
                                    .bg(field_bg)
                                    .border_1()
                                    .border_color(border)
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(fg)
                                    .child(prompt.server_display),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .w(px(88.0))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(cat.t("ssh.fingerprint_label").to_string()),
                            )
                            .child(
                                div()
                                    .id("ssh-host-fingerprint-value")
                                    .debug_selector(|| "ssh-host-fingerprint-value".to_string())
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(4.0))
                                    .bg(field_bg)
                                    .border_1()
                                    .border_color(border)
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(fg)
                                    .child(fingerprint_display),
                            )
                            .child(secondary_btn(
                                "ssh-host-copy-fp",
                                cat.t("common.copy").to_string(),
                                p,
                                cx,
                                Box::new(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        copy_fp.clone(),
                                    ));
                                }),
                            )),
                    ),
            )
            .child(div().text_xs().text_color(muted).child(known_hosts_display))
            .child(footer)
            .into_any_element(),
    )
}
