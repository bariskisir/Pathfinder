use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    /// Selects every committable file (staged, modified, deleted, renamed, untracked) in the active tab.
    pub fn select_committable_files(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let ff = self.settings.file_filters.clone();
        let search = self.file_filter_input.read(cx).value().to_string();
        let count = if let Some(tab) = self.active_tab_mut() {
            let (files, _) = tab.get_filtered_files(&ff, &search);
            let committable: Vec<String> = files
                .iter()
                .filter(|f| {
                    !f.is_unchanged()
                        && !f.is_ignored()
                        && !f.is_conflict
                        && !f.is_assume_unchanged()
                        && !f.is_skip_worktree()
                })
                .map(|f| f.path.clone())
                .collect();
            let n = committable.len();
            if n > 0 {
                tab.selected_files = committable;
            }
            n
        } else {
            0
        };
        if count > 0 {
            self.reload_active_diff_async(cx);
        }
        let msg = self.tf(
            "toast.selected_files_count",
            &[("count", &count.to_string())],
        );
        self.notify_toast(ToastKind::Info, msg, cx);
    }

    /// Selects all visible files in the same directory as the currently selected file.
    pub fn select_same_directory_files(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let ff = self.settings.file_filters.clone();
        let search = self.file_filter_input.read(cx).value().to_string();
        let Some(target_dir) = self.active_tab().and_then(|tab| {
            tab.selected_files.first().map(|p| {
                p.rsplit_once('/')
                    .map(|(d, _)| d.to_string())
                    .unwrap_or_default()
            })
        }) else {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        let count = if let Some(tab) = self.active_tab_mut() {
            let (files, _) = tab.get_filtered_files(&ff, &search);
            let matches: Vec<String> = files
                .iter()
                .filter(|f| f.relative_dir() == target_dir)
                .map(|f| f.path.clone())
                .collect();
            let n = matches.len();
            if n > 0 {
                tab.selected_files = matches;
            }
            n
        } else {
            0
        };
        if count > 0 {
            self.reload_active_diff_async(cx);
        }
        let msg = self.tf(
            "toast.selected_files_count",
            &[("count", &count.to_string())],
        );
        self.notify_toast(ToastKind::Info, msg, cx);
    }

    /// Resets the active directory filter back to the repository root.
    pub fn select_repository_root(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(tab) = self.active_tab_mut() {
            tab.selected_dir = None;
        }
        cx.notify();
    }

    /// Copies the filename (basename) of the currently selected file(s).
    pub fn copy_selected_file_name(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let names: Vec<String> = self
            .active_tab()
            .map(|tab| {
                tab.selected_files
                    .iter()
                    .map(|p| p.rsplit('/').next().unwrap_or(p).to_string())
                    .collect()
            })
            .unwrap_or_default();
        if names.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let joined = names.join("\n");
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(joined.clone()));
        let msg = self.tf("toast.copied", &[("value", &joined)]);
        self.notify_toast(ToastKind::Info, msg, cx);
    }

    /// Copies the selected commit's message (subject + body) to clipboard.
    pub fn copy_selected_commit_message(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some((repo, hash)) = self
            .active_tab()
            .and_then(|t| Some((t.repo.clone(), t.selected_commit_hash.clone()?)))
        else {
            let msg = self.t("toast.select_commit_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let text = cx
                    .background_executor()
                    .spawn(async move {
                        repo.commit_full_message(&hash)
                            .ok()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or(hash)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text.clone()));
                    let preview = text.lines().next().unwrap_or(&text).to_string();
                    let msg = app.tf("toast.copied", &[("value", &preview)]);
                    app.notify_toast(ToastKind::Info, msg, cx);
                });
            },
        )
        .detach();
    }

    /// Clears the Git command Output Console history.
    pub fn clear_output_log(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.runner.output_log().clear();
        let msg = self.t("toast.output_cleared").to_string();
        self.notify_toast(ToastKind::Info, msg, cx);
    }
}
