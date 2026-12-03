use crate::state::PathFinderApp;
use crate::state::repo_tab::JOURNAL_PAGE_SIZE;
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    /// Incrementally loads the next page of current-branch commits into the Journal pane
    /// off the UI thread as the user scrolls near the bottom.
    pub fn load_more_journal_commits(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if !tab.journal_has_more || tab.journal_loading_more {
            return;
        }
        tab.journal_loading_more = true;
        let skip = tab.journal.len();
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();

        self.journal_load_gen = self.journal_load_gen.wrapping_add(1);
        let my_gen = self.journal_load_gen;

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        repo.journal_page(skip, JOURNAL_PAGE_SIZE)
                            .unwrap_or_else(|_| (Vec::new(), false))
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if let Some(tab) = app
                        .tabs
                        .iter_mut()
                        .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        if my_gen == app.journal_load_gen {
                            let (rows, has_more) = result;
                            tab.append_journal_page(rows, has_more);
                        } else {
                            tab.journal_loading_more = false;
                        }
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }
}
