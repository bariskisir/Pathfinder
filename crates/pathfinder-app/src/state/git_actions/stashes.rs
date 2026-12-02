use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    pub fn preview_stash_diff(&mut self, selector: &str, cx: &mut Context<Self>) {
        let sel = selector.to_string();
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.selected_diff_lines.clear();
        tab.previewing_stash = Some(sel.clone());
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();

        self.diff_gen = self.diff_gen.wrapping_add(1);
        let my_gen = self.diff_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let diffs = cx
                    .background_executor()
                    .spawn(async move { repo.show_stash_diff(&sel).unwrap_or_default() })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.diff_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.current_diffs = Rc::new(diffs);
                        cx.notify();
                    }
                });
            },
        )
        .detach();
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
}
