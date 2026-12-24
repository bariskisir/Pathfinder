use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn edit_commit_message_async(&mut self, hash: String, new_message: String, cx: &mut Context<Self>) {
        if new_message.trim().is_empty() {
            let msg = self.t("toast.commit_message_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        let busy = self.t("busy.editing_commit_msg").to_string();
        let ok = self.t("toast.edited_commit_msg").to_string();
        let allow = self.settings.allow_modifying_pushed_commits;
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                repo.ensure_rewrite_allowed(&hash, allow)?;
                repo.edit_commit_message(&hash, &new_message)
            },
            cx,
        );
    }

    pub fn edit_commit_author_async(&mut self, hash: String, name: String, email: String, cx: &mut Context<Self>) {
        if name.trim().is_empty() || email.trim().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        let busy = self.t("busy.editing_commit_author").to_string();
        let ok = self.t("toast.edited_commit_author").to_string();
        let allow = self.settings.allow_modifying_pushed_commits;
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                repo.ensure_rewrite_allowed(&hash, allow)?;
                repo.edit_commit_author(&hash, &name, &email)
            },
            cx,
        );
    }

    pub fn squash_commit_async(
        &mut self,
        hash: String,
        squash_to_head: bool,
        new_message: String,
        cx: &mut Context<Self>,
    ) {
        if new_message.trim().is_empty() {
            let msg = self.t("toast.commit_message_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        if let Some(tab) = self.active_tab_mut() {
            tab.selected_commit_hashes.clear();
            tab.commit_selection_anchor = None;
        }
        let allow = self.settings.allow_modifying_pushed_commits;
        let busy = self.t("busy.squashing_commits").to_string();
        let ok = self.t("toast.squashed_commits").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                repo.ensure_rewrite_allowed(&hash, allow)?;
                if squash_to_head {
                    repo.squash_commits_to_head(&hash, &new_message)
                } else {
                    repo.ensure_rewrite_allowed(&format!("{hash}^"), allow)?;
                    repo.squash_commit_into_parent(&hash, &new_message)
                }
            },
            cx,
        );
    }

    pub fn rename_file_async(&mut self, old_path: String, new_path: String, cx: &mut Context<Self>) {
        if new_path.trim().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        let busy = self.t("busy.renaming_file").to_string();
        let ok = self.tf("toast.renamed_file", &[("path", new_path.trim())]);
        self.run_async_git_op(busy, ok, move |repo| repo.rename_file(&old_path, &new_path), cx);
    }

    pub fn confirm_delete_selected(&mut self, cx: &mut Context<Self>) {
        let paths = self.active_tab().map(|t| t.selected_files.clone()).unwrap_or_default();
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.open_menu = None;
        self.modal = ActiveModal::DeleteFileConfirm { paths };
        cx.notify();
    }

    pub fn execute_delete_files(&mut self, paths: Vec<String>, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let count_s = paths.len().to_string();
        let busy = self.t("busy.deleting_files").to_string();
        let ok = self.tf("toast.deleted_files", &[("count", &count_s)]);
        self.run_async_git_op(busy, ok, move |repo| repo.delete_files(&paths), cx);
    }

    pub fn rollback_file_to_commit(&mut self, hash: String, path: String, cx: &mut Context<Self>) {
        let busy = self.t("busy.rolling_back_file").to_string();
        let ok = self.tf("toast.rolled_back_file", &[("path", &path)]);
        self.run_async_git_op(busy, ok, move |repo| repo.checkout_file_at_commit(&hash, &path), cx);
    }

    pub fn save_file_at_commit_async(
        &mut self,
        hash: String,
        rel_path: String,
        dest: std::path::PathBuf,
        cx: &mut Context<Self>,
    ) {
        if dest.as_os_str().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        let dest_s = dest.display().to_string();
        let busy = self.t("busy.saving_file").to_string();
        let ok = self.tf("toast.saved_file_as", &[("path", &dest_s)]);
        self.run_async_git_op(busy, ok, move |repo| repo.save_file_at_commit(&hash, &rel_path, &dest), cx);
    }

    pub fn save_ignore_file_async(&mut self, local_exclude: bool, cx: &mut Context<Self>) {
        let content = self.code_editor_input.read(cx).value().to_string();
        self.modal = ActiveModal::None;
        let busy = self.t("busy.saving_ignore").to_string();
        let ok = self.t("toast.saved_ignore").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.write_ignore_file(&content, local_exclude), cx);
    }
}
