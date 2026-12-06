use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_index_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        let Some(rel_path) = self
            .active_tab()
            .and_then(|t| t.selected_files.first().cloned())
        else {
            let msg = self.t("toast.select_file_index_editor").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let wh = window.window_handle();
        let rp = rel_path.clone();
        let busy = self.tf("busy.opening_index_editor", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let contents = cx
                    .background_executor()
                    .spawn(async move { repo.read_index_editor_contents(&rp) })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        match contents {
                            Ok((head, index, worktree)) => {
                                let editor_text = index
                                    .clone()
                                    .or_else(|| worktree.clone())
                                    .unwrap_or_default();
                                app.code_editor_input
                                    .update(cx, |s, cx| s.set_value(editor_text, window, cx));
                                if let Some(tab) =
                                    app.tabs.iter_mut().find(|t| t.repo.root() == root)
                                {
                                    tab.special_view = ActiveSpecialView::IndexEditor {
                                        path: rel_path,
                                        head,
                                        index,
                                        worktree,
                                    };
                                }
                                cx.notify();
                            }
                            Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                        }
                    });
                });
            },
        )
        .detach();
    }

    pub fn save_index_editor(&mut self, cx: &mut Context<Self>) {
        let content = self.code_editor_input.read(cx).value().to_string();
        let Some(path) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::IndexEditor { path, .. } = &t.special_view {
                Some(path.clone())
            } else {
                None
            }
        }) else {
            return;
        };

        let busy = self.t("busy.writing_index").to_string();
        let ok = self.t("toast.index_updated").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.write_index_content(&path, content.as_bytes()),
            Some(Box::new(|app, _| {
                if let Some(tab) = app.active_tab_mut() {
                    tab.special_view = ActiveSpecialView::None;
                }
            })),
            cx,
        );
    }
}
