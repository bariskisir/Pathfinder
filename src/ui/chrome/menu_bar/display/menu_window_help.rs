use super::menu_view_panes::pane_visibility_entries;
use super::{MenuEntry, check, item, item_if};
use crate::foundation::{ISSUES_URL, Perspective, REPO_URL};
use crate::state::{ActiveModal, FocusedPane, PathFinderApp, PrefsTab};

pub(super) fn build_window_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let mut out = vec![
        item(
            "w-new",
            t("menu.window.new_window"),
            format!("{mod_key}+N"),
            Box::new(|a, w, cx| a.open_new_window(w, cx)),
        ),
        item(
            "w-standard",
            t("menu.window.standard"),
            "",
            Box::new(|a, w, cx| {
                a.set_perspective(Perspective::WorkingTree, cx);
                if w.is_fullscreen() {
                    w.toggle_fullscreen();
                }
                if w.is_maximized() {
                    w.zoom_window();
                }
            }),
        ),
        item_if(
            "w-log",
            t("menu.window.log"),
            "",
            app.active_tab().is_some(),
            Box::new(PathFinderApp::show_log_window),
        ),
        item("w-maximize", t("menu.window.maximize"), "", Box::new(|_, w, _| w.zoom_window())),
        item("w-minimize", t("menu.window.minimize"), "", Box::new(|_, w, _| w.minimize_window())),
        item("w-fullscreen", t("menu.window.full_screen"), "F11", Box::new(|_, w, _| w.toggle_fullscreen())),
        MenuEntry::Separator,
        item_if(
            "w-maximize-view",
            t(if app.maximized_pane.is_some() { "menu.window.restore_view" } else { "menu.window.maximize_view" }),
            "Shift+F11",
            app.can_manage_pane() || app.maximized_pane.is_some(),
            Box::new(|a, _, cx| a.toggle_maximized_pane(cx)),
        ),
        item_if(
            "w-hide-view",
            t("menu.window.hide_view"),
            "",
            app.can_manage_pane()
                && !matches!(
                    app.maximized_pane.unwrap_or(app.focused_pane),
                    FocusedPane::LogGraph | FocusedPane::CommitDiff | FocusedPane::CommitFiles
                ),
            Box::new(|a, w, cx| {
                let pane = a.maximized_pane.unwrap_or(a.focused_pane);
                a.set_pane_visible(pane, false, cx);
                w.focus(&a.focus_handle, cx);
            }),
        ),
        MenuEntry::Separator,
        item(
            "persp-wt",
            check(app.perspective == Perspective::WorkingTree, t("menu.view.working_tree")),
            "Alt+1",
            Box::new(|a, _, cx| a.set_perspective(Perspective::WorkingTree, cx)),
        ),
        item(
            "persp-rev",
            check(app.perspective == Perspective::Review, t("menu.view.review")),
            "Alt+2",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Review, cx)),
        ),
        item(
            "persp-wf",
            check(app.perspective == Perspective::Workflow, t("menu.view.workflow")),
            "Alt+3",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Workflow, cx)),
        ),
        item(
            "persp-log",
            check(app.perspective == Perspective::LogGraph, t("menu.view.log_graph")),
            "Alt+4",
            Box::new(|a, _, cx| a.set_perspective(Perspective::LogGraph, cx)),
        ),
        item(
            "persp-agents",
            check(app.perspective == Perspective::Agents, t("perspective.agents")),
            "Alt+5",
            Box::new(|a, _, cx| a.set_perspective(Perspective::Agents, cx)),
        ),
        MenuEntry::Separator,
        item(
            "w-next",
            t("menu.window.next_tab"),
            "",
            Box::new(|a, _, cx| {
                if !a.tabs.is_empty() {
                    let next = (a.active_tab_idx + 1) % a.tabs.len();
                    a.switch_tab(next, cx);
                }
            }),
        ),
        item(
            "w-prev",
            t("menu.window.prev_tab"),
            "",
            Box::new(|a, _, cx| {
                if !a.tabs.is_empty() {
                    let prev = (a.active_tab_idx + a.tabs.len() - 1) % a.tabs.len();
                    a.switch_tab(prev, cx);
                }
            }),
        ),
        item(
            "w-close",
            t("menu.window.close_tab"),
            format!("{mod_key}+W"),
            Box::new(|a, _, cx| {
                let idx = a.active_tab_idx;
                a.close_tab(idx, cx);
            }),
        ),
        MenuEntry::Separator,
    ];

    out.extend(pane_visibility_entries(app, mod_key));
    out.extend([
        MenuEntry::Separator,
        item("reset-layout", t("menu.view.reset_layout"), "", Box::new(|a, _, cx| a.reset_layout_and_columns(cx))),
    ]);

    if !app.tabs.is_empty() {
        out.push(MenuEntry::Separator);
        for (idx, tab) in app.tabs.iter().enumerate() {
            let name = tab.repo.repo_name();
            let active = idx == app.active_tab_idx;
            out.push(item(
                format!("w-tab-{idx}"),
                check(active, name),
                "",
                Box::new(move |a, _, cx| a.switch_tab(idx, cx)),
            ));
        }
    }
    out
}

pub(super) fn build_help_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "h-find-cmd",
            t("menu.help.find_command"),
            format!("{mod_key}+Shift+P"),
            Box::new(crate::state::PathFinderApp::open_command_palette),
        ),
        item(
            "h-find-obj",
            t("menu.help.find_object"),
            format!("{mod_key}+Alt+P"),
            Box::new(crate::state::PathFinderApp::open_find_object),
        ),
        MenuEntry::Separator,
        item("h-website", t("menu.help.website"), "", Box::new(|a, _, cx| a.open_external_url(REPO_URL, cx))),
        item("h-docs", t("menu.help.documentation"), "", Box::new(|a, _, cx| a.open_external_url(REPO_URL, cx))),
        item("h-issues", t("about.report_issue"), "", Box::new(|a, _, cx| a.open_external_url(ISSUES_URL, cx))),
        item(
            "h-shortcuts",
            t("menu.help.shortcuts"),
            "",
            Box::new(|a, w, cx| a.open_preferences_modal(PrefsTab::Shortcuts, w, cx)),
        ),
        item(
            "h-diag",
            t("menu.help.diagnostics"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::DiagnosticsDialog;
                cx.notify();
            }),
        ),
        MenuEntry::Separator,
        item("h-updates", t("menu.help.updates"), "", Box::new(|a, _, cx| a.check_for_updates_async(true, cx))),
        MenuEntry::Separator,
        item(
            "h-about",
            t("menu.help.about"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::AboutDialog;
                cx.notify();
            }),
        ),
    ]
}
