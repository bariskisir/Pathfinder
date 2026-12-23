use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use crate::foundation::{DiffViewMode, PathFinderPalette, highlight_line};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::syntax_token_color;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};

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
            .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
            .bg(if on { panel_bg } else { gpui_kit::transparent_black() })
            .border_b_2()
            .border_color(if on { accent } else { gpui_kit::transparent_black() })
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
        .child(sub_tab(0, "pr-ed-tab-preview", t("prefs.editor_preview"), cx))
        .child(sub_tab(1, "pr-ed-tab-behavior", t("prefs.editor_tab_behavior"), cx))
        .child(sub_tab(2, "pr-ed-tab-langs", t("prefs.editor_tab_languages"), cx));

    let body: gpui_kit::AnyElement = match active_sub {
        0 => {
            let mut preview = div()
                .w_full()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(border)
                .text_xs()
                .flex()
                .flex_col()
                .gap(px(2.0));
            for (lno, line) in SAMPLE_RUST.iter().enumerate() {
                let tokens = highlight_line("preview.rs", line);
                let mut row = div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().w(px(20.0)).text_right().text_color(muted).child(format!("{}", lno + 1)));
                let mut code = div().flex().items_center();
                for (kind, text) in tokens {
                    code = code.child(div().text_color(syntax_token_color(kind, fg, p)).child(text));
                }
                row = row.child(code);
                preview = preview.child(row);
            }
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(pref_section_heading(t("prefs.editor_preview"), p))
                .child(preview)
                .into_any_element()
        }
        2 => {
            let mut tbl = div().w_full().border_1().border_color(border).rounded(px(4.0)).flex().flex_col();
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
                        .child(div().text_color(muted).child(*pats)),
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

#[path = "editor_behavior.rs"]
mod editor_behavior;
use editor_behavior::render_behavior_tab;
