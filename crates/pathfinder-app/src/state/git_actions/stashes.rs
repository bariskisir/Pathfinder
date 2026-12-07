use crate::state::{ActiveModal, PathFinderApp, SplitFocusArea, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, point, px};
use std::rc::Rc;

impl PathFinderApp {
    /// Selects a stash entry in the Stashes list without replacing or hijacking the Changes pane.
    pub fn select_stash(&mut self, selector: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.previewing_stash = Some(selector.to_string());
        }
        cx.notify();
    }

    /// Opens the full-window multi-file Stash Inspector popup for `selector`.
    pub fn inspect_stash_popup(
        &mut self,
        selector: String,
        message: String,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;
        self.commit_inspector_focus = SplitFocusArea::List;
        self.commit_inspector_files_scroll
            .set_offset(point(px(0.0), px(0.0)));

        let Some((repo, canonical_root)) = self.active_tab_mut().map(|tab| {
            tab.previewing_stash = Some(selector.clone());
            tab.selected_stash_diffs = Rc::new(Vec::new());
            tab.commit_diff_scroll_handle
                .base_handle()
                .set_offset(point(px(0.0), px(0.0)));
            (tab.repo.clone(), tab.repo.root().to_path_buf())
        }) else {
            return;
        };

        self.detail_windows.focus_inspector = true;
        self.modal = ActiveModal::StashInspector {
            selector: selector.clone(),
            message,
            selected_file_idx: 0,
        };
        self.stash_gen = self.stash_gen.wrapping_add(1);
        let my_gen = self.stash_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let diffs = cx
                    .background_executor()
                    .spawn(async move {
                        let mut list = repo.show_stash_diff(&selector).unwrap_or_default();
                        list.sort_by(|a, b| {
                            a.display_path()
                                .to_lowercase()
                                .cmp(&b.display_path().to_lowercase())
                                .then_with(|| a.display_path().cmp(b.display_path()))
                        });
                        list
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.stash_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.selected_stash_diffs = Rc::new(diffs);
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }

    pub fn preview_stash_diff(&mut self, selector: &str, cx: &mut Context<Self>) {
        let message = self
            .active_tab()
            .and_then(|t| t.stashes.iter().find(|s| s.selector == selector))
            .map(|s| s.message.clone())
            .unwrap_or_else(|| selector.to_string());
        self.inspect_stash_popup(selector.to_string(), message, cx);
    }

    pub fn apply_stash(&mut self, selector: &str, cx: &mut Context<Self>) {
        let sel = selector.to_string();
        let busy = self.t("busy.applying_stash").to_string();
        let ok = self.tf("toast.applied_stash", &[("selector", &sel)]);
        self.run_async_git_op(busy, ok, move |repo| repo.apply_stash(&sel), cx);
    }

    pub fn pop_stash(&mut self, selector: &str, cx: &mut Context<Self>) {
        let sel = selector.to_string();
        let busy = self.t("busy.popping_stash").to_string();
        let ok = self.tf("toast.popped_stash", &[("selector", &sel)]);
        self.run_async_git_op(busy, ok, move |repo| repo.pop_stash(&sel), cx);
    }

    pub fn drop_stash(&mut self, selector: &str, cx: &mut Context<Self>) {
        let sel = selector.to_string();
        let busy = self.t("busy.dropping_stash").to_string();
        let ok = self.tf("toast.dropped_stash", &[("selector", &sel)]);
        self.run_async_git_op(busy, ok, move |repo| repo.drop_stash(&sel), cx);
    }

    pub fn request_clear_all_stashes(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if self.active_tab().is_some_and(|t| t.stashes.is_empty()) {
            let msg = self.t("stashes.empty").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        self.modal = ActiveModal::ClearStashesConfirm;
        cx.notify();
    }

    pub fn clear_all_stashes(&mut self, cx: &mut Context<Self>) {
        let busy = self.t("busy.clearing_stashes").to_string();
        let ok = self.t("toast.cleared_stashes").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.clear_stashes(), cx);
    }

    pub fn branch_from_stash(&mut self, branch_name: &str, selector: &str, cx: &mut Context<Self>) {
        let br = branch_name.to_string();
        let sel = selector.to_string();
        let busy = self.tf("busy.creating_branch", &[("name", &br)]);
        let ok = self.tf("toast.created_branch", &[("name", &br)]);
        self.run_async_git_op(busy, ok, move |repo| repo.branch_from_stash(&br, &sel), cx);
    }

    pub fn rename_stash_async(
        &mut self,
        selector: String,
        new_message: String,
        cx: &mut Context<Self>,
    ) {
        if new_message.trim().is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        let busy = self.t("busy.renaming_stash").to_string();
        let ok = self.t("toast.renamed_stash").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.rename_stash(&selector, &new_message),
            cx,
        );
    }

    pub fn apply_latest_stash(&mut self, cx: &mut Context<Self>) {
        let has_stash = self.active_tab().is_some_and(|t| !t.stashes.is_empty());
        if !has_stash {
            let msg = self.t("stashes.empty").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        self.apply_stash("stash@{0}", cx);
    }

    pub fn pop_latest_stash(&mut self, cx: &mut Context<Self>) {
        let has_stash = self.active_tab().is_some_and(|t| !t.stashes.is_empty());
        if !has_stash {
            let msg = self.t("stashes.empty").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        self.pop_stash("stash@{0}", cx);
    }

    /// Immediately stashes all local working tree changes (including untracked files)
    /// without opening the Save Stash options modal.
    pub fn quick_stash_all(&mut self, cx: &mut Context<Self>) {
        let opts = pathfinder_git::StashSaveOptions {
            message: None,
            include_untracked: true,
            keep_index: false,
            paths: Vec::new(),
        };
        let busy = self.t("busy.saving_stash").to_string();
        let ok = self.t("toast.saved_stash").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.save_stash(&opts), cx);
    }

    /// Immediately stashes only the currently selected files without opening a modal.
    pub fn quick_stash_selection(&mut self, cx: &mut Context<Self>) {
        let paths = self
            .active_tab()
            .map(|t| t.selected_files.clone())
            .unwrap_or_default();
        if paths.is_empty() {
            return;
        }
        let opts = pathfinder_git::StashSaveOptions {
            message: None,
            include_untracked: true,
            keep_index: false,
            paths,
        };
        let busy = self.t("busy.saving_stash").to_string();
        let ok = self.t("toast.saved_stash").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.save_stash(&opts), cx);
    }
}
