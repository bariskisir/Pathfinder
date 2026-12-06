use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_grep_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        self.modal_input_1
            .update(cx, |s, cx| s.set_value("", window, cx));
        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::GrepSearch {
                query: String::new(),
                case_insensitive: true,
                use_regex: false,
                matches: Vec::new(),
            };
        }
        cx.notify();
    }

    pub fn execute_grep_search(&mut self, cx: &mut Context<Self>) {
        let query = self.modal_input_1.read(cx).value().to_string();
        let Some((repo, root, case_insensitive, use_regex)) =
            self.active_tab_mut().and_then(|tab| {
                if let ActiveSpecialView::GrepSearch {
                    query: stored,
                    case_insensitive,
                    use_regex,
                    ..
                } = &mut tab.special_view
                {
                    *stored = query.clone();
                    Some((
                        tab.repo.clone(),
                        tab.repo.root().to_path_buf(),
                        *case_insensitive,
                        *use_regex,
                    ))
                } else {
                    None
                }
            })
        else {
            return;
        };
        let q = query.clone();
        let busy = self.tf("busy.searching_repo", &[("query", &query)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let found = cx
                    .background_executor()
                    .spawn(async move {
                        repo.grep(&q, case_insensitive, use_regex, None)
                            .unwrap_or_default()
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::GrepSearch { matches, .. } = &mut tab.special_view
                    {
                        *matches = found;
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }
}
