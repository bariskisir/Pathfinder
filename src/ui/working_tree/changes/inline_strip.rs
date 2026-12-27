use super::*;

pub(crate) fn render_changes_inline_strip(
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
            let cur = app.changes_find_match_idx.map_or(0, |idx| idx % count + 1);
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
                .child(div().w(px(220.0)).child(Input::new(&app.changes_find_input).small()))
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
                .child(div().text_xs().text_color(muted).child(cat.t("changes.menu_goto_line").to_string()))
                .child(div().w(px(120.0)).child(Input::new(&app.changes_goto_line_input).small()))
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
                div().text_xs().text_color(muted).mr(px(4.0)).child(cat.t("changes.menu_syntax_lang").to_string()),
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

    if app.settings.diff_mode == DiffViewMode::Unified
        && let Some(tab) = app.active_tab()
        && !tab.selected_diff_lines.is_empty()
    {
        let count = tab.selected_diff_lines.len();
        let is_wt = tab.diff_scope == DiffScope::WorkingTreeVsIndex;
        let is_staged = tab.diff_scope == DiffScope::IndexVsHead;
        if count > 0 && (is_wt || is_staged) {
            let err_fg = color_to_hsla(p.error_fg);
            let mut strip = div()
                .id("changes-line-sel-strip")
                .w_full()
                .px(px(8.0))
                .py(px(3.0))
                .bg(bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_xs();
            if is_wt {
                strip = strip
                    .child(
                        div()
                            .id("ch-sel-stage-lines")
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(accent)
                            .text_color(accent_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_line_selection(crate::git::PartialPatchAction::Stage, cx)
                            }))
                            .child(format!("{} ({count})", cat.t("changes.stage_lines"))),
                    )
                    .child(
                        div()
                            .id("ch-sel-disc-lines")
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(widget_bg)
                            .text_color(err_fg)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_line_selection(crate::git::PartialPatchAction::Discard, cx)
                            }))
                            .child(cat.t("changes.discard_lines").to_string()),
                    );
            } else {
                strip = strip.child(
                    div()
                        .id("ch-sel-unstage-lines")
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(3.0))
                        .bg(accent)
                        .text_color(accent_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_line_selection(crate::git::PartialPatchAction::Unstage, cx)
                        }))
                        .child(format!("{} ({count})", cat.t("changes.unstage_lines"))),
                );
            }
            strip = strip.child(
                div()
                    .id("ch-sel-clear-lines")
                    .ml_auto()
                    .px(px(5.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .text_color(muted)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover).text_color(fg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.active_tab_mut() {
                            t.selected_diff_lines.clear();
                        }
                        cx.notify();
                    }))
                    .child("×"),
            );
            return Some(strip.into_any_element());
        }
    }

    None
}
