use super::controls::rs_chip_row;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_encoding_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let cur_enc = app.modal_input_1.read(cx).value().trim().to_string();
    let cur_eol = app.repo_settings_draft.core_autocrlf.clone();
    let enc_presets = [
        ("UTF-8", "UTF-8".to_string()),
        ("UTF-16", "UTF-16".to_string()),
        ("ISO-8859-1", "ISO-8859-1".to_string()),
        ("Windows-1252", "Windows-1252".to_string()),
        ("Windows-1254", "Windows-1254".to_string()),
        ("Shift_JIS", "Shift_JIS".to_string()),
    ];
    let eol_opts = [
        ("", cat.t("repo_settings.eol_default").to_string()),
        ("true", "true (CRLF)".to_string()),
        ("input", "input (LF)".to_string()),
        ("false", "false".to_string()),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(modal_field(
            cat.t("repo_settings.text_encoding").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(rs_chip_row(
            "rs-enc-preset",
            &enc_presets,
            &cur_enc,
            p,
            cx,
            |this, val, w, cx| {
                this.repo_settings_draft.text_encoding = val.to_string();
                this.modal_input_1
                    .update(cx, |s, cx| s.set_value(val, w, cx));
                cx.notify();
            },
        ))
        .child(
            div()
                .pt(px(4.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(cat.t("repo_settings.line_endings").to_string()),
                )
                .child(rs_chip_row(
                    "rs-eol",
                    &eol_opts,
                    &cur_eol,
                    p,
                    cx,
                    |this, val, _, cx| {
                        this.repo_settings_draft.core_autocrlf = val.to_string();
                        cx.notify();
                    },
                )),
        )
        .into_any_element()
}

pub(super) fn render_tag_grouping_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> gpui_kit::AnyElement {
    let muted = color_to_hsla(p.muted_fg);

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.t("repo_settings.tag_group_desc").to_string()),
        )
        .child(modal_field(
            cat.t("repo_settings.tag_group_patterns").to_string(),
            &app.modal_input_1,
            muted,
        ))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.t("repo_settings.tag_group_hint").to_string()),
        )
        .child(modal_field(
            cat.t("repo_settings.tag_single_patterns").to_string(),
            &app.modal_input_2,
            muted,
        ))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.t("repo_settings.tag_single_hint").to_string()),
        )
        .into_any_element()
}
