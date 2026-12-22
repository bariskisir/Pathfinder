use crate::state::{ActiveModal, ActiveSpecialView, CloneStep, PathFinderApp};
use crate::theme_bridge::{
    apply_appearance_preferences, apply_theme_with_system_hint, window_appearance_is_dark,
};
use gpui_kit::component::input::{EditorState, InputEvent, InputState, TextareaState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::{AppContext, Context, Entity, Subscription, WeakEntity, Window};
use pathfinder_core::{AppSettings, ThemePreference};

pub(super) fn new_ui_scale_slider(
    settings: &AppSettings,
    cx: &mut Context<PathFinderApp>,
) -> Entity<SliderState> {
    let pct = settings.normalized_ui_scale_percent() as f32;
    cx.new(|_| {
        SliderState::new()
            .min(75.0)
            .max(300.0)
            .step(5.0)
            .default_value(pct)
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn register_app_subscriptions(
    file_filter_input: &Entity<InputState>,
    branch_filter_input: &Entity<InputState>,
    blame_file_filter_input: &Entity<InputState>,
    commit_message_input: &Entity<TextareaState>,
    log_search_input: &Entity<InputState>,
    modal_input_1: &Entity<InputState>,
    modal_input_2: &Entity<InputState>,
    modal_input_3: &Entity<InputState>,
    code_editor_input: &Entity<EditorState>,
    file_compare_line_input: &Entity<InputState>,
    index_editor_line_input: &Entity<InputState>,
    ui_scale_slider: &Entity<SliderState>,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Vec<Subscription> {
    let mut subs = Vec::new();
    subs.push(cx.observe_window_appearance(window, |this, window, cx| {
        if this.settings.theme == ThemePreference::System {
            let is_dark = window_appearance_is_dark(window.appearance());
            this.palette =
                apply_theme_with_system_hint(ThemePreference::System, is_dark, Some(window), cx);
            let s = this.settings.ui_scale_factor();
            apply_appearance_preferences(
                this.settings.ui_font_size * s,
                this.settings.mono_font_size * s,
                this.settings.scrollbar_always_visible,
                cx,
            );
            cx.notify();
        }
    }));
    subs.push(cx.observe_window_bounds(window, |this, window, _cx| {
        this.record_window_bounds(window, false);
    }));
    let weak_close: WeakEntity<PathFinderApp> = cx.entity().downgrade();
    window.on_window_should_close(cx, move |window, cx| {
        weak_close
            .update(cx, |this, cx| this.handle_window_close_request(window, cx))
            .unwrap_or(true)
    });
    for inp in [
        file_filter_input,
        branch_filter_input,
        blame_file_filter_input,
    ] {
        subs.push(cx.subscribe(inp, |_this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change) {
                cx.notify();
            }
        }));
    }
    subs.push(
        cx.subscribe(commit_message_input, |_this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change) {
                cx.notify();
            }
        }),
    );
    subs.push(
        cx.subscribe(log_search_input, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::PressEnter { .. }) {
                this.load_log_page_async(0, cx);
            }
        }),
    );
    subs.push(
        cx.subscribe(modal_input_1, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::PressEnter { .. })
                && this
                    .active_tab()
                    .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::GrepSearch { .. }))
            {
                this.execute_grep_search(cx);
            } else if matches!(evt, InputEvent::Change)
                && matches!(this.modal, ActiveModal::CloneRepo(_))
            {
                cx.notify();
            }
        }),
    );
    subs.push(
        cx.subscribe(modal_input_2, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change) && matches!(this.modal, ActiveModal::CloneRepo(_))
            {
                cx.notify();
            }
        }),
    );
    subs.push(
        cx.subscribe(modal_input_3, |this, _inp, evt: &InputEvent, cx| {
            if matches!(evt, InputEvent::Change)
                && let ActiveModal::CloneRepo(st) = &mut this.modal
            {
                if st.step == CloneStep::LocalDirectory {
                    st.dir_name_auto = false;
                }
                cx.notify();
            }
        }),
    );
    subs.push(cx.subscribe_in(
        code_editor_input,
        window,
        |this, _inp, evt: &InputEvent, window, cx| {
            if matches!(evt, InputEvent::Change) {
                this.on_file_compare_full_editor_changed(window, cx);
                this.on_index_editor_full_editor_changed(window, cx);
                cx.notify();
            }
        },
    ));
    subs.push(cx.subscribe_in(
        file_compare_line_input,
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
        index_editor_line_input,
        window,
        |this, _inp, evt: &InputEvent, window, cx| match evt {
            InputEvent::Change => this.on_index_editor_inline_line_changed(window, cx),
            InputEvent::PressEnter { .. } if !this.detail_windows.enabled => {
                this.on_index_editor_inline_enter(window, cx);
            }
            _ => {}
        },
    ));
    subs.push(cx.subscribe_in(
        ui_scale_slider,
        window,
        |this, _sl, evt: &SliderEvent, window, cx| match *evt {
            SliderEvent::Change(v) | SliderEvent::Release(v) => {
                this.set_ui_scale_percent(v.start().round() as u16, Some(window), cx);
            }
        },
    ));
    subs
}

/// Opens the initial CLI repository, or—when `reopen_last_repos` is enabled—the single
/// last-active repository so startup never opens every saved project at once.
pub(super) fn open_startup_repositories(
    app: &mut PathFinderApp,
    initial_repo: Option<std::path::PathBuf>,
    cx: &mut Context<PathFinderApp>,
) {
    if let Some(p) = initial_repo {
        app.selected_repo_path = Some(p.clone());
        let _ = app.open_repository_path(p, cx);
        return;
    }
    if app.settings.reopen_last_repos {
        let target = app
            .settings
            .open_tabs
            .iter()
            .rev()
            .find(|p| p.is_dir())
            .cloned()
            .or_else(|| {
                app.settings
                    .ordered_repos()
                    .into_iter()
                    .find(|r| r.path.is_dir())
                    .map(|r| r.path)
            })
            .or_else(|| std::env::current_dir().ok());

        if let Some(p) = target {
            app.selected_repo_path = Some(p.clone());
            let _ = app.open_repository_path(p, cx);
        }
    }
}
