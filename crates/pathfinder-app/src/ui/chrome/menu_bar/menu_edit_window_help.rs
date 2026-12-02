use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp, PrefsTab, ToastKind};

pub(super) fn build_edit_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "copy-rel",
            t("menu.edit.copy_rel"),
            "",
            Box::new(|a, _, cx| {
                if let Some(p) = a
                    .active_tab()
                    .and_then(|tab| tab.selected_files.first().cloned())
                {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(p.clone()));
                    let msg = a.tf("toast.copied", &[("value", &p)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                } else {
                    let msg = a.t("toast.select_file_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                }
            }),
        ),
        item(
            "copy-full",
            t("menu.edit.copy_full"),
            "",
            Box::new(|a, _, cx| {
                if let Some(full) = a.active_tab().and_then(|tab| {
                    tab.selected_files
                        .first()
                        .map(|p| tab.repo.root().join(p).to_string_lossy().into_owned())
                }) {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(full.clone()));
                    let msg = a.tf("toast.copied", &[("value", &full)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                } else {
                    let msg = a.t("toast.select_file_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                }
            }),
        ),
        item(
            "copy-sha",
            t("menu.edit.copy_sha"),
            "",
            Box::new(|a, _, cx| {
                if let Some(sha) = a
                    .active_tab()
                    .and_then(|tab| tab.selected_commit_hash.clone())
                {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(sha.clone()));
                    let msg = a.tf("toast.copied", &[("value", &sha)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                } else {
                    let msg = a.t("toast.select_commit_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                }
            }),
        ),
        MenuEntry::Separator,
        item(
            "prefs",
            t("menu.edit.preferences"),
            format!("{mod_key}+,"),
            Box::new(|a, w, cx| {
                a.open_preferences_modal(PrefsTab::Appearance, w, cx);
            }),
        ),
    ]
}

pub(super) fn build_window_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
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
    ]
}

pub(super) fn build_help_menu(app: &PathFinderApp) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    vec![
        item(
            "h-shortcuts",
            t("menu.help.shortcuts"),
            "",
            Box::new(|a, w, cx| {
                a.open_preferences_modal(PrefsTab::Shortcuts, w, cx);
            }),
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
        item(
            "h-updates",
            t("menu.help.updates"),
            "",
            Box::new(|a, _, cx| a.check_for_updates_async(true, cx)),
        ),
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
