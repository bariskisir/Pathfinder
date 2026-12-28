use super::{MenuEntry, item, item_if};
use crate::foundation::Perspective;
use crate::state::{ActiveModal, PathFinderApp, PrefsTab, ToastKind};

pub(super) fn build_edit_menu(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let target = app.active_tab().and_then(|tab| tab.selected_commit_hash.clone());
    vec![
        item(
            "filter-files",
            t("menu.edit.filter_files"),
            format!("{mod_key}+F"),
            Box::new(|a, w, cx| {
                if !matches!(a.perspective, Perspective::WorkingTree | Perspective::Review) {
                    a.set_perspective(Perspective::WorkingTree, cx);
                }
                a.file_filter_input.update(cx, |s, cx| s.focus(w, cx));
            }),
        ),
        MenuEntry::Separator,
        item(
            "select-committable",
            t("menu.edit.select_committable"),
            "",
            Box::new(|a, _, cx| a.select_committable_files(cx)),
        ),
        item(
            "select-dir",
            t("menu.edit.select_directory"),
            "",
            Box::new(|a, _, cx| a.select_same_directory_files(cx)),
        ),
        item(
            "select-root",
            t("menu.edit.select_repo_root"),
            "",
            Box::new(|a, _, cx| a.select_repository_root(cx)),
        ),
        MenuEntry::Separator,
        item("copy-name", t("menu.edit.copy_name"), "", Box::new(|a, _, cx| a.copy_selected_file_name(cx))),
        item(
            "copy-full",
            t("menu.edit.copy_full"),
            "Alt+Insert",
            Box::new(|a, _, cx| {
                if let Some(full) = a.active_tab().and_then(|tab| {
                    tab.selected_files.first().map(|p| tab.repo.root().join(p).to_string_lossy().into_owned())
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
            "copy-rel",
            t("menu.edit.copy_rel"),
            "Alt+Shift+Insert",
            Box::new(|a, _, cx| {
                if let Some(p) = a.active_tab().and_then(|tab| tab.selected_files.first().cloned()) {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(p.clone()));
                    let msg = a.tf("toast.copied", &[("value", &p)]);
                    a.notify_toast(ToastKind::Info, msg, cx);
                } else {
                    let msg = a.t("toast.select_file_first").to_string();
                    a.notify_toast(ToastKind::Warning, msg, cx);
                }
            }),
        ),
        item("copy-msg", t("menu.edit.copy_message"), "", Box::new(|a, _, cx| a.copy_selected_commit_message(cx))),
        item_if(
            "copy-link",
            t("menu.edit.copy_link"),
            "",
            target.as_deref().and_then(|hash| app.commit_web_url(hash)).is_some(),
            Box::new(move |a, _, cx| {
                if let Some(hash) = &target {
                    a.copy_commit_link(hash, cx);
                }
            }),
        ),
        item(
            "copy-sha",
            t("menu.edit.copy_sha"),
            "",
            Box::new(|a, _, cx| {
                if let Some(sha) = a.active_tab().and_then(|tab| tab.selected_commit_hash.clone()) {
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
            "clear-output",
            t("menu.edit.clear_output"),
            format!("{mod_key}+Backspace"),
            Box::new(|a, _, cx| a.clear_output_log(cx)),
        ),
        MenuEntry::Separator,
        item(
            "configure-toolbar",
            t("menu.edit.configure_toolbar"),
            "",
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::ConfigureToolbar;
                cx.notify();
            }),
        ),
        item(
            "prefs",
            t("menu.edit.preferences"),
            format!("{mod_key}+,"),
            Box::new(|a, w, cx| a.open_preferences_modal(PrefsTab::Appearance, w, cx)),
        ),
    ]
}
