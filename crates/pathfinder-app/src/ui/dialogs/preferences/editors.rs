use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::syntax_token_color;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{DiffViewMode, PathFinderPalette, highlight_line};

const SAMPLE_RUST: &[&str] = &[
    "// Live syntax preview",
    "pub fn format_summary(count: usize) -> String {",
    "    let label = \"changes\";",
    "    format!(\"{count} {label}\")",
    "}",
];

const LANG_MAPPINGS: &[(&str, &str)] = &[
    ("Rust", "*.rs"),
    ("TypeScript / JavaScript", "*.ts, *.tsx, *.js, *.jsx"),
    ("Python", "*.py"),
    ("JSON / TOML / YAML", "*.json, *.toml, *.yml, *.yaml"),
    ("C / C++", "*.c, *.h, *.cpp, *.hpp"),
    ("Go / Java / C#", "*.go, *.java, *.cs"),
    ("Markdown / HTML / CSS", "*.md, *.html, *.css"),
];

/// `Built-in Text Editors` page matching Screenshots 151–153:
/// 3 inner tabs (`Font and Colors` with live syntax preview, `Behavior`, `Languages`).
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
    let accent = color_to_hsla(p.accent_blue);
    let panel_bg = color_to_hsla(p.sidebar_bg);
    let active_sub = app.prefs_editor_tab;

    let sub_tab = |idx: u8, id: &'static str, label: String, cx: &mut Context<PathFinderApp>| {
        let on = active_sub == idx;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(10.0))
            .py(px(5.0))
            .rounded_t(px(4.0))
            .cursor_pointer()
            .text_xs()
            .font_weight(if on {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .bg(if on {
                panel_bg
            } else {
                gpui_kit::transparent_black()
            })
            .border_b_2()
            .border_color(if on {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if on { fg } else { muted })
            .on_click(cx.listener(move |a, _, _, cx| {
                a.prefs_editor_tab = idx;
                cx.notify();
            }))
            .child(label)
    };

    let tab_bar = div()
        .w_full()
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(sub_tab(0, "pr-ed-tab-font", t("prefs.editor_tab_font"), cx))
        .child(sub_tab(
            1,
            "pr-ed-tab-behavior",
            t("prefs.editor_tab_behavior"),
            cx,
        ))
        .child(sub_tab(
            2,
            "pr-ed-tab-langs",
            t("prefs.editor_tab_languages"),
            cx,
        ));

    let body: gpui_kit::AnyElement = match active_sub {
        0 => {
            let mono_fs = app.settings.mono_font_size;
            let mut preview = div()
                .w_full()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(border)
                .font_family("Consolas")
                .text_xs()
                .flex()
                .flex_col()
                .gap(px(2.0));
            for (lno, line) in SAMPLE_RUST.iter().enumerate() {
                let tokens = highlight_line("preview.rs", line);
                let mut row = div().flex().items_center().gap(px(8.0)).child(
                    div()
                        .w(px(20.0))
                        .text_right()
                        .text_color(muted)
                        .child(format!("{}", lno + 1)),
                );
                let mut code = div().flex().items_center();
                for (kind, text) in tokens {
                    code = code.child(
                        div()
                            .text_color(syntax_token_color(kind, fg, p))
                            .child(text),
                    );
                }
                row = row.child(code);
                preview = preview.child(row);
            }
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().text_color(muted).child(t("prefs.mono_font_size")))
                        .child(pref_pill(
                            "pr-ed-mfs-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size - 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        ))
                        .child(format!("{mono_fs:.1}px"))
                        .child(pref_pill(
                            "pr-ed-mfs-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size + 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        )),
                )
                .child(pref_section_heading(t("prefs.editor_preview"), p))
                .child(preview)
                .into_any_element()
        }
        2 => {
            let mut tbl = div()
                .w_full()
                .border_1()
                .border_color(border)
                .rounded(px(4.0))
                .flex()
                .flex_col();
            for (lang, pats) in LANG_MAPPINGS {
                tbl = tbl.child(
                    div()
                        .h(px(25.0))
                        .px(px(8.0))
                        .border_b_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_color(fg).child(*lang))
                        .child(div().font_family("Consolas").text_color(muted).child(*pats)),
                );
            }
            tbl.into_any_element()
        }
        _ => render_behavior_tab(app, p, cx),
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(tab_bar)
        .child(body)
        .into_any_element()
}

fn render_behavior_tab(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let split = app.settings.diff_mode == DiffViewMode::Split;
    let compact = app.settings.diff_compact;
    let word_wrap = app.settings.diff_word_wrap;
    let ws = app.settings.ignore_whitespace;
    let wl = app.settings.word_level_diff;
    let line_nums = app.settings.show_line_numbers;
    let ctx_lines = app.settings.diff_context_lines;
    let max_lines = app.settings.max_diff_lines;
    let eb = &app.settings.editor_behavior;

    let mut ctx_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().text_color(muted).child(t("prefs.context_lines")));
    for n in [1u32, 3, 5, 10] {
        ctx_row = ctx_row.child(pref_pill(
            format!("pr-ctx-{n}"),
            format!("{n}"),
            ctx_lines == n,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.diff_context_lines = n;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ));
    }

    let mut mdl_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(div().text_color(muted).child(t("prefs.max_diff_lines")));
    for (lim, lbl) in [
        (1000usize, "1,000".to_string()),
        (4000, "4,000".to_string()),
        (10000, "10,000".to_string()),
        (0, t("prefs.unlimited")),
    ] {
        mdl_row = mdl_row.child(pref_pill(
            format!("pr-mdl-{lim}"),
            lbl,
            max_lines == lim,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.max_diff_lines = lim;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(pref_chk_row(
            "pr-split",
            t("menu.view.split_diff"),
            split,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.toggle_diff_view_mode(
                    if split {
                        DiffViewMode::Unified
                    } else {
                        DiffViewMode::Split
                    },
                    cx,
                );
            }),
        ))
        .child(pref_chk_row(
            "pr-compact",
            t("prefs.diff_compact"),
            compact,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_diff_compact(cx)),
        ))
        .child(pref_chk_row(
            "pr-wrap",
            t("prefs.diff_word_wrap"),
            word_wrap,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_diff_word_wrap(cx)),
        ))
        .child(pref_chk_row(
            "pr-ws",
            t("prefs.ignore_whitespace"),
            ws,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_ignore_whitespace(cx)),
        ))
        .child(pref_chk_row(
            "pr-wl",
            t("prefs.word_level_diff"),
            wl,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.word_level_diff = !a.settings.word_level_diff;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(pref_chk_row(
            "pr-ln",
            t("prefs.show_line_numbers"),
            line_nums,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_line_numbers = !a.settings.show_line_numbers;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-ed-ws",
            t("prefs.editor_show_ws"),
            app.settings.show_whitespace_chars,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_whitespace_chars = !a.settings.show_whitespace_chars;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-ed-hl",
            t("prefs.editor_highlight_line"),
            eb.highlight_current_line,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.editor_behavior.highlight_current_line =
                    !a.settings.editor_behavior.highlight_current_line;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(ctx_row)
        .child(mdl_row)
        .into_any_element()
}
