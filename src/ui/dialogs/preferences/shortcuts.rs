use crate::foundation::PathFinderPalette;
use crate::state::{ColumnResizeTarget, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::chrome::configurable_shortcuts;
use crate::ui::widgets::col_resize_handle;
use crate::ui::widgets::modal_field;
use crate::ui::widgets::primary_btn;
use crate::ui::widgets::secondary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;

pub(super) fn render(app: &PathFinderApp, p: &PathFinderPalette, cx: &mut Context<PathFinderApp>) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let filter = app.prefs_shortcuts_filter_input.read(cx).value().trim().to_lowercase();
    let labels = crate::ui::chrome::shortcut_labels(app);
    let all = configurable_shortcuts();
    let total_count = all.len();
    let sel_idx = app.prefs_selected_shortcut_idx;

    let mut matched = Vec::new();
    for (idx, sc) in all.iter().enumerate() {
        let category = match sc.category.label() {
            "Changes" => t("pane.changes"),
            "Log Graph" => t("perspective.log_graph"),
            "File Compare" => t("view.file_compare_title"),
            name => t(&format!("menu.{}", name.to_lowercase())),
        };
        let label = labels.get(sc.id).cloned().unwrap_or_else(|| {
            let key = match sc.id {
                "files.select_all" => "common.select_all",
                "app.quit" => "menu.repo.quit",
                "view.toggle_output" => "menu.view.pane_output",
                "local.use_message_for_commit" => "ctx.commit.use_message",
                "compare.save" => "common.save",
                "log.edit_message" => "ctx.commit.edit_message",
                other => other,
            };
            if app.t(key) == key { sc.label.to_string() } else { t(key) }
        });
        let cmd_text = format!("[{category}] {label}");
        let default_disp = sc.display();
        let active_disp =
            app.settings.custom_shortcuts.get(sc.id).cloned().unwrap_or_else(|| default_disp.clone());

        if !filter.is_empty()
            && !cmd_text.to_lowercase().contains(&filter)
            && !active_disp.to_lowercase().contains(&filter)
        {
            continue;
        }
        matched.push((idx, cmd_text, active_disp, default_disp));
    }
    let matched_count = matched.len();
    let cmd_w = app.column_width(ColumnResizeTarget::PrefsShortcutCommand);
    let bind_w = app.column_width(ColumnResizeTarget::PrefsShortcutBinding);
    let active_drag = app.active_col_resize.map(|d| d.target);

    let mut table =
        div().id("pr-sc-list").w_full().border_1().border_color(border).rounded(px(4.0)).flex().flex_col().child(
            div()
                .h(px(24.0))
                .px(px(8.0))
                .bg(sidebar_bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(muted)
                .child(
                    div()
                        .w(px(cmd_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(format!("{} ({matched_count}/{total_count})", t("prefs.shortcut_col_command"))),
                )
                .child(col_resize_handle(
                    "col-resize-sc-cmd",
                    ColumnResizeTarget::PrefsShortcutCommand,
                    active_drag == Some(ColumnResizeTarget::PrefsShortcutCommand),
                    p,
                    cx,
                ))
                .child(
                    div()
                        .w(px(bind_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(t("prefs.shortcut_col_shortcut")),
                )
                .child(col_resize_handle(
                    "col-resize-sc-bind",
                    ColumnResizeTarget::PrefsShortcutBinding,
                    active_drag == Some(ColumnResizeTarget::PrefsShortcutBinding),
                    p,
                    cx,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(t("prefs.shortcut_col_default")),
                ),
        );

    for (idx, cmd_text, active_disp, default_disp) in matched {
        let is_sel = sel_idx == Some(idx);
        let val_for_click = active_disp.clone();
        table = table.child(
            div()
                .id(SharedString::from(format!("pr-sc-row-{idx}")))
                .h(px(24.0))
                .px(px(8.0))
                .border_b_1()
                .border_color(border.opacity(0.4))
                .flex()
                .items_center()
                .gap(px(7.0))
                .cursor_pointer()
                .text_xs()
                .bg(if is_sel { sel_bg } else { gpui_kit::transparent_black() })
                .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |a, _, w, cx| {
                    a.prefs_selected_shortcut_idx = Some(idx);
                    a.prefs_shortcuts_assign_input.update(cx, |s, cx| s.set_value(val_for_click.clone(), w, cx));
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(cmd_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_sel { sel_fg } else { fg })
                        .child(cmd_text),
                )
                .child(
                    div()
                        .w(px(bind_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_sel { sel_fg } else { accent })
                        .child(active_disp),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_sel { sel_fg } else { muted })
                        .child(default_disp),
                ),
        );
    }

    let assign_bar = div()
        .flex()
        .items_end()
        .gap(px(6.0))
        .child(div().flex_1().child(modal_field(
            t("prefs.shortcut_col_shortcut"),
            &app.prefs_shortcuts_assign_input,
            muted,
        )))
        .child(primary_btn(
            "pr-sc-assign",
            t("prefs.shortcut_assign"),
            p,
            cx,
            Box::new(|a, _, cx| {
                if let Some(idx) = a.prefs_selected_shortcut_idx
                    && let Some(sc) = configurable_shortcuts().get(idx)
                {
                    let binding = a.prefs_shortcuts_assign_input.read(cx).value().trim().to_string();
                    if binding.is_empty() {
                        a.settings.custom_shortcuts.remove(sc.id);
                    } else {
                        a.settings.custom_shortcuts.retain(|_, key| !key.eq_ignore_ascii_case(&binding));
                        a.settings.custom_shortcuts.insert(sc.id.to_string(), binding);
                    }
                    a.persist_settings();
                    cx.notify();
                }
            }),
        ))
        .child(secondary_btn(
            "pr-sc-clear",
            t("prefs.shortcut_clear"),
            p,
            cx,
            Box::new(|a, w, cx| {
                if let Some(idx) = a.prefs_selected_shortcut_idx
                    && let Some(sc) = configurable_shortcuts().get(idx)
                {
                    a.settings.custom_shortcuts.remove(sc.id);
                    a.prefs_shortcuts_assign_input.update(cx, |s, cx| s.set_value("", w, cx));
                    a.persist_settings();
                    cx.notify();
                }
            }),
        ))
        .child(secondary_btn(
            "pr-sc-reset",
            t("prefs.shortcut_reset"),
            p,
            cx,
            Box::new(|a, w, cx| {
                a.settings.custom_shortcuts.clear();
                a.prefs_shortcuts_assign_input.update(cx, |s, cx| s.set_value("", w, cx));
                a.persist_settings();
                cx.notify();
            }),
        ));

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(modal_field(t("prefs.low_level_filter"), &app.prefs_shortcuts_filter_input, muted))
        .child(assign_bar)
        .child(table)
        .into_any_element()
}
