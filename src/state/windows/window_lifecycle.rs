use super::*;

impl PathFinderApp {
    pub fn handle_window_close_request(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.guard_unsaved_compare(false, cx) {
            return false;
        }
        let handle = window.window_handle();
        if live_main_window_count(cx) > 1 {
            self.record_window_bounds(window, true);
            self.close_all_detached_detail_windows(cx);
            unregister_main_window(handle, cx);
            window.remove_window();
            return false;
        }
        if self.confirmed_exit || !self.settings.confirm_before_exit {
            self.record_window_bounds(window, true);
            self.close_all_detached_detail_windows(cx);
            unregister_main_window(handle, cx);
            true
        } else {
            self.request_exit(window, cx);
            false
        }
    }

    pub fn open_new_window(&mut self, window: &Window, cx: &mut Context<Self>) {
        let cascaded = capture_bounds_state(window, self.settings.window_bounds).map(|b| WindowBoundsState {
            x: b.x + 32.0,
            y: b.y + 32.0,
            width: b.width,
            height: b.height,
            maximized: false,
        });
        let settings_clone = self.settings.clone();
        let settings_path_clone = self.settings_path.clone();
        let detached = self.detail_windows.enabled;

        cx.spawn(async move |_, cx: &mut AsyncApp| {
            cx.update(|cx| {
                #[allow(unused_mut)]
                let mut bounds = resolve_saved_window_bounds(cascaded, false, 1260.0, 780.0, cx);
                #[cfg(any(test, feature = "test-support"))]
                if let WindowBounds::Maximized(rect) = bounds {
                    bounds = WindowBounds::Windowed(rect);
                }
                let options = build_os_window_options(
                    format!("{APP_NAME} v{APP_VERSION}"),
                    bounds,
                    size(px(WindowBoundsState::MIN_WIDTH), px(WindowBoundsState::MIN_HEIGHT)),
                );
                if let Err(err) = gpui_kit::open_window(options, cx, move |new_window, cx| {
                    cx.new(|cx| {
                        let mut app =
                            PathFinderApp::new(settings_clone, settings_path_clone, None, new_window, cx);
                        app.set_detached_detail_windows(detached);
                        app
                    })
                }) {
                    tracing::error!(error = %err, "failed to open new Pathfinder window");
                }
            });
        })
        .detach();
    }

    pub fn open_repository_in_new_window(&mut self, path: PathBuf, window: &Window, cx: &mut Context<Self>) {
        self.open_repo_window(path, None, window, cx);
    }

    pub(crate) fn show_log_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();
        if self.perspective == crate::foundation::Perspective::LogGraph {
            self.focus_pane(crate::state::FocusedPane::LogGraph, window, cx);
        } else if let Some(tab) = self.active_tab() {
            self.open_repo_window(
                tab.repo.root().to_owned(),
                Some(crate::foundation::Perspective::LogGraph),
                window,
                cx,
            );
        }
    }

    fn open_repo_window(
        &mut self,
        path: PathBuf,
        perspective: Option<crate::foundation::Perspective>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let caller_handle = window.window_handle();
        let cascaded = capture_bounds_state(window, self.settings.window_bounds).map(|b| WindowBoundsState {
            x: b.x + 32.0,
            y: b.y + 32.0,
            width: b.width,
            height: b.height,
            maximized: false,
        });
        let settings_clone = self.settings.clone();
        let settings_path_clone = self.settings_path.clone();
        let detached = self.detail_windows.enabled;

        cx.spawn(async move |_, cx: &mut AsyncApp| {
            let original = path.clone();
            let canonical = cx
                .background_executor()
                .spawn(async move { std::fs::canonicalize(&original).unwrap_or(original) })
                .await;
            cx.update(|cx| {
                if let Some(existing) = find_window_for_repo(&canonical, Some(caller_handle), perspective, cx)
                    .or_else(|| find_window_for_repo(&path, Some(caller_handle), perspective, cx))
                {
                    let _ = existing.update(cx, |_, win, _| win.activate_window());
                    return;
                }

                if cx.has_global::<MainWindowRegistry>() {
                    let mut entries = std::mem::take(&mut cx.global_mut::<MainWindowRegistry>().entries);
                    prune_dead_windows(&mut entries, cx);
                    cx.global_mut::<MainWindowRegistry>().entries = entries;
                }
                #[allow(unused_mut)]
                let mut bounds = resolve_saved_window_bounds(cascaded, false, 1260.0, 780.0, cx);
                #[cfg(any(test, feature = "test-support"))]
                if let WindowBounds::Maximized(rect) = bounds {
                    bounds = WindowBounds::Windowed(rect);
                }
                let options = build_os_window_options(
                    format!("{APP_NAME} v{APP_VERSION}"),
                    bounds,
                    size(px(WindowBoundsState::MIN_WIDTH), px(WindowBoundsState::MIN_HEIGHT)),
                );
                if let Err(err) = gpui_kit::open_window(options, cx, move |new_window, cx| {
                    cx.new(|cx| {
                        let mut app =
                            PathFinderApp::new(settings_clone, settings_path_clone, Some(path), new_window, cx);
                        if let Some(p) = perspective {
                            app.perspective = p;
                            app.focused_pane = crate::state::FocusedPane::LogGraph;
                        }
                        app.set_detached_detail_windows(detached);
                        app
                    })
                }) {
                    tracing::error!(error = %err, "failed to open Pathfinder window for repository");
                }
            });
        })
        .detach();
    }

    pub fn request_exit(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.guard_unsaved_compare(false, cx) {
            return;
        }
        if self.confirmed_exit || !self.settings.confirm_before_exit {
            self.confirm_and_quit_app(window, cx);
            return;
        }
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        self.context_menu = None;
        self.exit_confirm_dont_show = false;
        self.modal = crate::state::ActiveModal::ExitConfirm;
        self.activate_main_window(cx);
        cx.notify();
    }

    pub fn confirm_and_quit_app(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.exit_confirm_dont_show && self.settings.confirm_before_exit {
            self.settings.confirm_before_exit = false;
            self.persist_settings();
        }
        self.confirmed_exit = true;
        self.modal = crate::state::ActiveModal::None;
        self.record_window_bounds(window, true);
        self.close_all_detached_detail_windows(cx);
        cx.quit();
    }

    pub fn quit_app(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.request_exit(window, cx);
    }

    pub fn formatted_window_title(&self) -> String {
        let app_ver = format!("{APP_NAME} v{APP_VERSION}");
        let Some(tab) = self.active_tab() else {
            return app_ver;
        };
        let repo_name = tab.repo.repo_name();
        let branch = tab.status.branch.display_name();
        let repo_path = tab.repo.root().display();
        format!("{repo_name} [{branch}] ({repo_path}) - {app_ver}")
    }

    pub fn sync_window_title(&mut self, window: &mut Window) {
        let title = self.formatted_window_title();
        if title != self.last_window_title {
            self.last_window_title = title.clone();
            window.set_window_title(&title);
        }
    }
}
