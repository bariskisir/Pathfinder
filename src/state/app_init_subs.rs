use crate::foundation::{AppSettings, ThemePreference};
use crate::state::{ActiveModal, ActiveSpecialView, CloneStep, PathFinderApp};
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::{AppContext, Context, Entity, Subscription, WeakEntity, Window};

pub(super) fn new_ui_scale_slider(settings: &AppSettings, cx: &mut Context<PathFinderApp>) -> Entity<SliderState> {
    let pct = settings.normalized_ui_scale_percent() as f32;
    cx.new(|_| SliderState::new().min(75.0).max(300.0).step(5.0).default_value(pct))
}

impl PathFinderApp {
    pub(super) fn register_subscriptions(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let mut subs = vec![crate::ui::chrome::subscribe(cx)];
        subs.push(cx.observe_window_appearance(window, |this, window, cx| {
            if this.settings.theme == ThemePreference::System {
                this.refresh_theme(None, Some(window), cx);
            }
        }));
        subs.push(cx.observe_window_bounds(window, |this, window, _cx| {
            this.record_window_bounds(window, false);
        }));
        let weak_close: WeakEntity<PathFinderApp> = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            weak_close.update(cx, |this, cx| this.handle_window_close_request(window, cx)).unwrap_or(true)
        });
        for inp in [
            &self.file_filter_input,
            &self.branch_filter_input,
            &self.blame_file_filter_input,
            &self.prefs_search_input,
            &self.prefs_low_level_filter_input,
            &self.prefs_shortcuts_filter_input,
        ] {
            subs.push(cx.subscribe(inp, |_this, _inp, evt: &InputEvent, cx| {
                if matches!(evt, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        subs.push(cx.subscribe(&self.changes_find_input, |this, _, evt: &InputEvent, cx| match evt {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { shift, .. } if this.changes_find_open && !this.has_blocking_main_modal() => {
                this.step_changes_find(if *shift { -1 } else { 1 }, cx);
            }
            _ => {}
        }));
        subs.push(cx.subscribe_in(
            &self.changes_goto_line_input,
            window,
            |this, _, evt: &InputEvent, window, cx| match evt {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. }
                    if this.changes_goto_line_open && !this.has_blocking_main_modal() =>
                {
                    this.execute_changes_goto_line(window, cx);
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe(&self.commit_message_input, |_this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&self.log_search_input, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::PressEnter { .. }) {
                this.load_log_page_async(0, cx);
            }
        }));
        subs.push(cx.subscribe(&self.review_ui.search_input, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::PressEnter { .. }) {
                this.submit_review_search(cx);
            }
        }));
        subs.push(cx.subscribe(&self.revision_filter, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.filter_revisions(cx);
            }
        }));
        subs.push(cx.subscribe_in(&self.modal_input_1, window, |this, _inp, evt: &InputEvent, window, cx| {
            if matches!(evt, InputEvent::PressEnter { .. }) {
                if matches!(this.modal, ActiveModal::CommandPalette | ActiveModal::FindObject { .. }) {
                    this.activate_quick_find_selection(window, cx);
                } else if this
                    .active_tab()
                    .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::GrepSearch { .. }))
                {
                    this.execute_grep_search(cx);
                }
            } else if matches!(evt, InputEvent::Change) {
                if matches!(this.modal, ActiveModal::CommandPalette | ActiveModal::FindObject { .. }) {
                    this.quick_find_selected_idx = 0;
                    this.quick_find_scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
                    cx.notify();
                } else if matches!(this.modal, ActiveModal::CreateBranch | ActiveModal::CreateTag { .. }) {
                    cx.notify();
                } else if matches!(&this.modal, ActiveModal::CloneRepo(st) if st.step == CloneStep::Repository) {
                    this.sync_clone_inputs_to_state(cx);
                    cx.notify();
                }
            }
        }));
        subs.push(cx.subscribe(&self.modal_input_2, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change) && matches!(this.modal, ActiveModal::CloneRepo(_)) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&self.modal_input_3, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change)
                && let ActiveModal::CloneRepo(st) = &mut this.modal
            {
                if st.step == CloneStep::LocalDirectory {
                    st.dir_name_auto = false;
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&self.code_editor_input, window, |this, _inp, evt: &InputEvent, window, cx| {
            if matches!(evt, InputEvent::Change) {
                this.on_file_compare_full_editor_changed(window, cx);
                this.on_index_editor_full_editor_changed(window, cx);
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(
            &self.file_compare_line_input,
            window,
            |this, _inp, evt: &InputEvent, window, cx| match evt {
                InputEvent::Change => this.on_file_compare_inline_line_changed(window, cx),
                InputEvent::PressEnter { .. } if !this.detail_windows.enabled => {
                    this.on_file_compare_inline_enter(window, cx);
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe_in(
            &self.index_editor_line_input,
            window,
            |this, _inp, evt: &InputEvent, window, cx| match evt {
                InputEvent::Change => this.on_index_editor_inline_line_changed(window, cx),
                InputEvent::PressEnter { .. } if !this.detail_windows.enabled => {
                    this.on_index_editor_inline_enter(window, cx);
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe_in(&self.ui_scale_slider, window, |this, _sl, evt: &SliderEvent, window, cx| {
            match *evt {
                SliderEvent::Change(v) | SliderEvent::Release(v) => {
                    this.set_ui_scale_percent(v.start().round() as u16, Some(window), cx);
                }
            }
        }));
        subs
    }
}

pub(super) fn open_startup_repositories(
    app: &mut PathFinderApp,
    initial_repo: Option<std::path::PathBuf>,
    cx: &mut Context<PathFinderApp>,
) {
    let explicit = initial_repo.filter(|path| path.is_absolute() || path.is_dir());
    let target = explicit.or_else(|| {
        if !app.settings.reopen_last_repos {
            return None;
        }
        app.settings
            .open_tabs
            .iter()
            .rev()
            .chain(app.settings.recent_repos.iter().rev().map(|repo| &repo.path))
            .find(|path| path.join(".git").exists())
            .cloned()
    });
    if let Some(path) = target {
        app.selected_repo_path = Some(path.clone());
        let _ = app.open_repository_path(path, cx);
    }
}

impl PathFinderApp {
    pub(super) fn start_services(
        &mut self,
        git_available: bool,
        auto_check_updates: bool,
        initial_repo: Option<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if git_available {
            open_startup_repositories(self, initial_repo, cx);
        }
        self.refresh_closed_repo_remote_urls_async(cx);
        if auto_check_updates && !cfg!(any(test, feature = "test-support")) {
            self.check_for_updates_async(false, cx);
        }
        if self.settings.telemetry_enabled && !cfg!(any(test, feature = "test-support")) {
            self.track_startup_telemetry(cx);
        }
        if !cfg!(any(test, feature = "test-support")) {
            self.start_watcher_poll_loop(cx);
            self.start_inactive_auto_fetch_loop(cx);
            self.start_diff_cache_cleanup_loop(cx);
            self.refresh_review_auth_status_async(cx);
        }
    }
}
