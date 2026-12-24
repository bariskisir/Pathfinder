use crate::git::LogQuery;
use crate::state::repo_tab::{JOURNAL_PAGE_SIZE, JournalComparison};
use crate::state::{PathFinderApp, RightLowerTab, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub(crate) fn show_journal_comparison(&mut self, name: &str, remote: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let Some(branch) = tab.branches.iter().find(|b| b.name == name && b.is_remote == remote && !b.is_current)
        else {
            return;
        };
        tab.right_lower_tab = RightLowerTab::Journal;
        tab.journal_comparison = Some(JournalComparison {
            full_ref: branch.full_ref.clone(),
            name: branch.name.clone(),
            commits: Vec::new(),
            loading: true,
        });
        self.reload_journal_comparison(cx);
    }

    pub(crate) fn clear_journal_comparison(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.journal_comparison_request = tab.journal_comparison_request.wrapping_add(1);
            tab.journal_comparison = None;
            cx.notify();
        }
    }

    pub(crate) fn reload_journal_comparison(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let Some(comparison) = tab.journal_comparison.as_mut() else {
            return;
        };
        if !tab.branches.iter().any(|b| b.full_ref == comparison.full_ref && !b.is_current) {
            self.clear_journal_comparison(cx);
            return;
        }
        comparison.loading = true;
        let query = LogQuery {
            branch_or_ref: Some(comparison.full_ref.clone()),
            max_count: JOURNAL_PAGE_SIZE,
            first_parent: true,
            ..Default::default()
        };
        let repo = tab.repo.clone();
        tab.journal_comparison_request = tab.journal_comparison_request.wrapping_add(1);
        let request = (tab.session_id, tab.journal_comparison_request);
        cx.notify();

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let result = cx.background_executor().spawn(async move { repo.log(&query) }).await;
            let _ = this.update(cx, |app, cx| {
                let Some(comparison) = app
                    .tabs
                    .iter_mut()
                    .find(|tab| (tab.session_id, tab.journal_comparison_request) == request)
                    .and_then(|tab| tab.journal_comparison.as_mut())
                else {
                    return;
                };
                comparison.loading = false;
                match result {
                    Ok(commits) => comparison.commits = commits,
                    Err(error) => {
                        comparison.commits.clear();
                        app.notify_toast(ToastKind::Error, error.to_string(), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
