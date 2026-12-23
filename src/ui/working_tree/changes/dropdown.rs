use super::*;

pub(super) fn render_changes_dropdown(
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
        cmi("chm-move-opp", t("changes.menu_show_opposite_move"), "O", false, None, Box::new(|_, _, _| {})),
        cmi("chm-move-pin", t("changes.menu_pin_move_overlay"), "P", false, None, Box::new(|_, _, _| {})),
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
            ChangesMenuEntry::Item { id, label, shortcut, enabled, marker, action } => {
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
                    row = row.child(div().flex_shrink_0().text_color(muted).whitespace_nowrap().child(shortcut));
                }
                if enabled {
                    row = row.cursor_pointer().hover(move |s| s.bg(sel_bg).text_color(sel_fg)).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.changes_menu_open = false;
                            action(this, window, cx);
                        }),
                    );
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
