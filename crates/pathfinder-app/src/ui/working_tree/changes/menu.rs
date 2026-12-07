//! Changes pane hamburger menu (`≡`) with comparison scope, ignore options,
//! layout/view toggles, inline Find / Go to Line / Syntax Language strips, and defaults.

use crate::state::{PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    Anchor, AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, anchored, deferred, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette, PlatformKind, current_platform};
use pathfinder_git::DiffScope;

enum ChangesMenuEntry {
    Separator,
    Item {
        id: &'static str,
        label: String,
        shortcut: String,
        enabled: bool,
        marker: Option<&'static str>,
        action: AppActionFn,
    },
}

fn cmi(
    id: &'static str,
    label: String,
    shortcut: impl Into<String>,
    enabled: bool,
    marker: Option<&'static str>,
    action: AppActionFn,
) -> ChangesMenuEntry {
    ChangesMenuEntry::Item {
        id,
        label,
        shortcut: shortcut.into(),
        enabled,
        marker,
        action,
    }
}

fn mod_prefix() -> &'static str {
    if current_platform() == PlatformKind::MacOs {
        "⌘"
    } else {
        "Ctrl+"
    }
}

pub(super) fn render_changes_menu_btn(
    app: &PathFinderApp,
    scope: &DiffScope,
    has_diff_lines: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);
    let is_open = app.changes_menu_open;
    let tip = cat.t("changes.menu_tooltip").to_string();

    let popup = is_open.then(|| render_changes_dropdown(app, scope, has_diff_lines, p, cat, cx));

    div()
        .relative()
        .flex_shrink_0()
        .child(
            div()
                .id("changes-menu-btn")
                .debug_selector(|| "changes-menu-btn".to_string())
                .w(px(22.0))
                .h(px(20.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .bg(if is_open {
                    hover
                } else {
                    gpui_kit::transparent_black()
                })
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    let next = !this.changes_menu_open;
                    this.set_changes_menu_open(next, cx);
                }))
                .child(
                    Icon::new(IconName::Menu)
                        .size(px(12.0))
                        .text_color(if is_open { accent } else { muted }),
                ),
        )
        .when_some(popup, gpui_kit::ParentElement::child)
}

fn render_changes_dropdown(
    app: &PathFinderApp,
    scope: &DiffScope,
    has_diff_lines: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let t = |k: &str| cat.t(k).to_string();
    let bg = color_to_hsla(p.menu_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.accent_blue);
    let sel_fg = color_to_hsla(p.accent_blue_fg);
    let mp = mod_prefix();

    let s = &app.settings;
    let entries = vec![
        cmi(
            "chm-reload",
            t("changes.menu_reload"),
            "Shift+F5",
            true,
            None,
            Box::new(|a, _, cx| a.reload_active_diff_async(cx)),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-head-index",
            t("changes.menu_head_vs_index"),
            "",
            true,
            (*scope == DiffScope::IndexVsHead).then_some("•"),
            Box::new(|a, _, cx| a.set_explicit_diff_scope(DiffScope::IndexVsHead, cx)),
        ),
        cmi(
            "chm-index-wt",
            t("changes.menu_index_vs_wt"),
            "",
            true,
            (*scope == DiffScope::WorkingTreeVsIndex).then_some("•"),
            Box::new(|a, _, cx| a.set_explicit_diff_scope(DiffScope::WorkingTreeVsIndex, cx)),
        ),
        cmi(
            "chm-automatic",
            t("changes.menu_automatic"),
            "",
            true,
            s.diff_scope_automatic.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_scope_automatic(cx)),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-ignore-ws",
            t("changes.menu_ignore_ws"),
            "",
            true,
            s.ignore_whitespace.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_ignore_whitespace(cx)),
        ),
        cmi(
            "chm-ignore-case",
            t("changes.menu_ignore_case"),
            "",
            true,
            s.diff_ignore_case.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_ignore_case(cx)),
        ),
        cmi(
            "chm-ignore-eol",
            t("changes.menu_ignore_eol"),
            "",
            true,
            s.diff_ignore_eol.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_ignore_eol(cx)),
        ),
        cmi(
            "chm-detect-moves",
            t("changes.menu_detect_moves"),
            "",
            true,
            s.diff_detect_moves.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_detect_moves(cx)),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-syntax-lang",
            t("changes.menu_syntax_lang"),
            "",
            true,
            None,
            Box::new(|a, _, cx| {
                a.changes_find_open = false;
                a.changes_goto_line_open = false;
                a.changes_lang_picker_open = !a.changes_lang_picker_open;
                cx.notify();
            }),
        ),
        cmi(
            "chm-compact",
            t("changes.compact"),
            format!("{mp}."),
            true,
            s.diff_compact.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_compact(cx)),
        ),
        cmi(
            "chm-wrap",
            t("changes.word_wrap"),
            "",
            true,
            s.diff_word_wrap.then_some("✓"),
            Box::new(|a, _, cx| a.toggle_diff_word_wrap(cx)),
        ),
        cmi(
            "chm-unified",
            t("changes.unified"),
            "",
            true,
            (s.diff_mode == DiffViewMode::Unified).then_some("•"),
            Box::new(|a, _, cx| a.toggle_diff_view_mode(DiffViewMode::Unified, cx)),
        ),
        cmi(
            "chm-split",
            t("changes.side_by_side"),
            "",
            true,
            (s.diff_mode == DiffViewMode::Split).then_some("•"),
            Box::new(|a, _, cx| a.toggle_diff_view_mode(DiffViewMode::Split, cx)),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-find",
            t("changes.menu_find"),
            format!("{mp}F"),
            true,
            None,
            Box::new(PathFinderApp::open_changes_find),
        ),
        cmi(
            "chm-find-next",
            t("changes.menu_find_next"),
            "F3",
            has_diff_lines,
            None,
            Box::new(|a, _, cx| a.step_changes_find(1, cx)),
        ),
        cmi(
            "chm-find-prev",
            t("changes.menu_find_prev"),
            "Shift+F3",
            has_diff_lines,
            None,
            Box::new(|a, _, cx| a.step_changes_find(-1, cx)),
        ),
        cmi(
            "chm-goto-line",
            t("changes.menu_goto_line"),
            format!("{mp}G"),
            has_diff_lines,
            None,
            Box::new(PathFinderApp::open_changes_goto_line),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-move-opp",
            t("changes.menu_show_opposite_move"),
            "O",
            false,
            None,
            Box::new(|_, _, _| {}),
        ),
        cmi(
            "chm-move-pin",
            t("changes.menu_pin_move_overlay"),
            "P",
            false,
            None,
            Box::new(|_, _, _| {}),
        ),
        ChangesMenuEntry::Separator,
        cmi(
            "chm-settings",
            t("changes.menu_settings"),
            "",
            true,
            None,
            Box::new(|a, w, cx| a.open_preferences_modal(PrefsTab::Diff, w, cx)),
        ),
        cmi(
            "chm-remember",
            t("changes.menu_remember_default"),
            "",
            true,
            None,
            Box::new(|a, _, cx| a.remember_changes_defaults(cx)),
        ),
    ];

    let mut list = div()
        .id("changes-menu-popup")
        .debug_selector(|| "changes-menu-popup".to_string())
        .min_w(px(280.0))
        .p(px(4.0))
        .rounded(px(5.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .flex()
        .flex_col()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_mouse_down_out(cx.listener(|this, _evt: &MouseDownEvent, _, cx| {
            this.set_changes_menu_open(false, cx);
        }));

    for entry in entries {
        match entry {
            ChangesMenuEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            ChangesMenuEntry::Item {
                id,
                label,
                shortcut,
                enabled,
                marker,
                action,
            } => {
                let mut row = div()
                    .id(id)
                    .debug_selector(move || id.to_string())
                    .h(px(23.0))
                    .px(px(6.0))
                    .rounded(px(3.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .text_xs()
                    .text_color(if enabled { fg } else { muted })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .w(px(14.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(marker.unwrap_or("")),
                            )
                            .child(div().whitespace_nowrap().child(label)),
                    );
                if !shortcut.is_empty() {
                    row = row.child(
                        div()
                            .flex_shrink_0()
                            .text_color(muted)
                            .whitespace_nowrap()
                            .child(shortcut),
                    );
                }
                if enabled {
                    row = row
                        .cursor_pointer()
                        .hover(move |s| s.bg(sel_bg).text_color(sel_fg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.changes_menu_open = false;
                            action(this, window, cx);
                        }));
                }
                list = list.child(row);
            }
        }
    }

    deferred(
        anchored()
            .anchor(Anchor::TopRight)
            .snap_to_window_with_margin(px(8.0))
            .child(div().mt(px(2.0)).child(list)),
    )
    .with_priority(15)
    .into_any_element()
}

/// Optional inline utility strip beneath the Changes header (Find, Go to Line, or Syntax Language).
pub(super) fn render_changes_inline_strip(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> Option<AnyElement> {
    let bg = color_to_hsla(p.panel_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    if app.changes_find_open {
        let count = app.count_changes_find_matches(cx);
        let match_lbl = if count == 0 {
            cat.t("changes.find_no_matches").to_string()
        } else {
            let cur = (app.changes_find_match_idx % count) + 1;
            format!("{cur}/{count}")
        };
        return Some(
            div()
                .id("changes-find-strip")
                .w_full()
                .px(px(8.0))
                .py(px(4.0))
                .bg(bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .w(px(220.0))
                        .child(Input::new(&app.changes_find_input).small()),
                )
                .child(div().text_xs().text_color(muted).child(match_lbl))
                .child(
                    div()
                        .id("ch-find-prev")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(widget_bg)
                        .text_xs()
                        .text_color(fg)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, _, cx| this.step_changes_find(-1, cx)))
                        .child("▲"),
                )
                .child(
                    div()
                        .id("ch-find-next")
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(widget_bg)
                        .text_xs()
                        .text_color(fg)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, _, cx| this.step_changes_find(1, cx)))
                        .child("▼"),
                )
                .child(
                    div()
                        .id("ch-find-close")
                        .ml_auto()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .text_xs()
                        .text_color(muted)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover).text_color(fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.changes_find_open = false;
                            cx.notify();
                        }))
                        .child("×"),
                )
                .into_any_element(),
        );
    }

    if app.changes_goto_line_open {
        return Some(
            div()
                .id("changes-goto-strip")
                .w_full()
                .px(px(8.0))
                .py(px(4.0))
                .bg(bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(cat.t("changes.menu_goto_line").to_string()),
                )
                .child(
                    div()
                        .w(px(120.0))
                        .child(Input::new(&app.changes_goto_line_input).small()),
                )
                .child(
                    div()
                        .id("ch-goto-ok")
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(3.0))
                        .bg(accent)
                        .text_xs()
                        .text_color(accent_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.execute_changes_goto_line(cx)))
                        .child(cat.t("common.ok").to_string()),
                )
                .child(
                    div()
                        .id("ch-goto-close")
                        .ml_auto()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .text_xs()
                        .text_color(muted)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover).text_color(fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.changes_goto_line_open = false;
                            cx.notify();
                        }))
                        .child("×"),
                )
                .into_any_element(),
        );
    }

    if app.changes_lang_picker_open {
        let langs: [(&str, Option<&str>); 13] = [
            ("Auto", None),
            ("Rust", Some("rs")),
            ("TypeScript", Some("ts")),
            ("JavaScript", Some("js")),
            ("Python", Some("py")),
            ("JSON", Some("json")),
            ("TOML", Some("toml")),
            ("Markdown", Some("md")),
            ("HTML", Some("html")),
            ("CSS", Some("css")),
            ("Go", Some("go")),
            ("C/C++", Some("cpp")),
            ("Plain Text", Some("txt")),
        ];
        let mut bar = div()
            .id("changes-lang-strip")
            .w_full()
            .px(px(8.0))
            .py(px(4.0))
            .bg(bg)
            .border_b_1()
            .border_color(border)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .mr(px(4.0))
                    .child(cat.t("changes.menu_syntax_lang").to_string()),
            );
        for (idx, (label, ext)) in langs.iter().enumerate() {
            let active = app.changes_syntax_override.as_deref() == *ext;
            let ext_owned = ext.map(str::to_string);
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("ch-lang-{idx}")))
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .text_xs()
                    .cursor_pointer()
                    .bg(if active { accent } else { widget_bg })
                    .text_color(if active { accent_fg } else { fg })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.changes_syntax_override = ext_owned.clone();
                        this.changes_lang_picker_open = false;
                        cx.notify();
                    }))
                    .child(*label),
            );
        }
        bar = bar.child(
            div()
                .id("ch-lang-close")
                .ml_auto()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .text_xs()
                .text_color(muted)
                .cursor_pointer()
                .hover(move |s| s.bg(hover).text_color(fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.changes_lang_picker_open = false;
                    cx.notify();
                }))
                .child("×"),
        );
        return Some(bar.into_any_element());
    }

    None
}
