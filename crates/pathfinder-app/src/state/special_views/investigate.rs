use crate::state::{ActiveSpecialView, PathFinderApp, SplitFocusArea, ToastKind};
use gpui_kit::{Context, WeakEntity, Window};
use pathfinder_git::{InvestigateMode, InvestigateQuery};

impl PathFinderApp {
    /// Opens the dedicated History Investigation (`git log -L` / `-S` / `-G`) view.
    pub fn open_investigate_view(
        &mut self,
        path: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;
        self.special_view_focus = SplitFocusArea::List;

        let target_path = path
            .or_else(|| {
                self.active_tab()
                    .and_then(|t| t.selected_files.first().cloned())
            })
            .unwrap_or_default();

        let query = InvestigateQuery {
            path: target_path.clone(),
            mode: if target_path.is_empty() {
                InvestigateMode::Text
            } else {
                InvestigateMode::LineRange
            },
            start_line: Some(1),
            end_line: Some(25),
            symbol: String::new(),
            search: String::new(),
            max_count: 100,
        };

        self.modal_input_1
            .update(cx, |s, cx| s.set_value(target_path.clone(), window, cx));
        if query.mode == InvestigateMode::LineRange {
            self.modal_input_2
                .update(cx, |s, cx| s.set_value("1".to_string(), window, cx));
            self.modal_input_3
                .update(cx, |s, cx| s.set_value("25".to_string(), window, cx));
        } else {
            self.modal_input_2
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
            self.modal_input_3
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }

        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::Investigate {
                query,
                entries: Vec::new(),
                selected_idx: None,
                error: None,
            };
        }
        cx.notify();

        if !target_path.is_empty() {
            self.run_investigate_query(cx);
        }
    }

    /// Switches the active Investigation mode and resets helper input fields cleanly.
    pub fn set_investigate_mode(
        &mut self,
        mode: InvestigateMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let ActiveSpecialView::Investigate { query, error, .. } = &mut tab.special_view else {
            return;
        };
        query.mode = mode;
        *error = None;
        let v2 = match mode {
            InvestigateMode::LineRange => query.start_line.unwrap_or(1).to_string(),
            InvestigateMode::Symbol => query.symbol.clone(),
            InvestigateMode::Text | InvestigateMode::Regex => query.search.clone(),
        };
        let v3 = if mode == InvestigateMode::LineRange {
            query.end_line.unwrap_or(25).to_string()
        } else {
            String::new()
        };
        self.modal_input_2
            .update(cx, |s, cx| s.set_value(v2, window, cx));
        self.modal_input_3
            .update(cx, |s, cx| s.set_value(v3, window, cx));
        cx.notify();
    }

    /// Executes the active History Investigation query off the UI thread.
    pub fn run_investigate_query(&mut self, cx: &mut Context<Self>) {
        let path_val = self.modal_input_1.read(cx).value().trim().to_string();
        let val_2 = self.modal_input_2.read(cx).value().trim().to_string();
        let val_3 = self.modal_input_3.read(cx).value().trim().to_string();

        let Some((repo, root, query)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::Investigate { query, error, .. } = &mut tab.special_view else {
                return None;
            };
            query.path = path_val;
            match query.mode {
                InvestigateMode::LineRange => {
                    let start = val_2.parse::<u32>().unwrap_or(1).max(1);
                    let end = val_3.parse::<u32>().unwrap_or(start).max(start);
                    query.start_line = Some(start);
                    query.end_line = Some(end);
                }
                InvestigateMode::Symbol => query.symbol = val_2,
                InvestigateMode::Text | InvestigateMode::Regex => query.search = val_2,
            }
            *error = None;
            Some((
                tab.repo.clone(),
                tab.repo.root().to_path_buf(),
                query.clone(),
            ))
        }) else {
            return;
        };

        let busy = self.t("busy.investigating").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { repo.investigate(&query) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::Investigate {
                            entries,
                            selected_idx,
                            error,
                            ..
                        } = &mut tab.special_view
                    {
                        match res {
                            Ok(result) => {
                                *error = None;
                                *selected_idx = (!result.entries.is_empty()).then_some(0);
                                *entries = result.entries;
                            }
                            Err(err) => {
                                let msg = err.to_string();
                                *error = Some(msg.clone());
                                app.notify_toast(ToastKind::Warning, msg, cx);
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub fn select_investigate_entry(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::Investigate {
                entries,
                selected_idx,
                ..
            } = &mut tab.special_view
            && idx < entries.len()
        {
            *selected_idx = Some(idx);
            cx.notify();
        }
    }
}
