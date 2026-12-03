use crate::state::{ActiveModal, ActiveSpecialView, CloneStep, PathFinderApp};
use crate::theme_bridge::{
    apply_appearance_preferences, apply_theme_with_system_hint, window_appearance_is_dark,
};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::{Context, Entity, Subscription, WeakEntity, Window};
use pathfinder_core::ThemePreference;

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
    code_editor_input: &Entity<TextareaState>,
    file_compare_line_input: &Entity<InputState>,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Vec<Subscription> {
    let mut subscriptions = Vec::new();

    // Live OS theme change listener
    subscriptions.push(cx.observe_window_appearance(window, |this, window, cx| {
        if this.settings.theme == ThemePreference::System {
            let is_dark = window_appearance_is_dark(window.appearance());
            this.palette =
                apply_theme_with_system_hint(ThemePreference::System, is_dark, Some(window), cx);
            apply_appearance_preferences(
                this.settings.ui_font_size,
                this.settings.mono_font_size,
                this.settings.scrollbar_always_visible,
                cx,
            );
            cx.notify();
        } else {
            // Re-assert Pathfinder's explicit Light/Dark native title bar if the OS theme changes.
            crate::native_titlebar::sync_native_window_titlebar(window, &this.palette);
        }
    }));

    // Persist window coordinates, dimensions, and maximized state whenever moved/resized/closed
    subscriptions.push(cx.observe_window_bounds(window, |this, window, _cx| {
        this.record_window_bounds(window, false);
    }));
    let weak_close: WeakEntity<PathFinderApp> = cx.entity().downgrade();
    window.on_window_should_close(cx, move |window, cx| {
        let _ = weak_close.update(cx, |this, _| {
            this.record_window_bounds(window, true);
        });
        true
    });

    // Live input subscriptions so filters, character rulers, and Enter search work immediately!
    subscriptions.push(cx.subscribe(
        file_filter_input,
        |_this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        },
    ));
    subscriptions.push(cx.subscribe(
        branch_filter_input,
        |_this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        },
    ));
    subscriptions.push(cx.subscribe(
        blame_file_filter_input,
        |_this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        },
    ));
    subscriptions.push(cx.subscribe(
        commit_message_input,
        |_this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        },
    ));
    subscriptions.push(
        cx.subscribe(log_search_input, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.load_log_page_async(0, cx);
            }
        }),
    );
    subscriptions.push(
        cx.subscribe(modal_input_1, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && this
                    .active_tab()
                    .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::GrepSearch { .. }))
            {
                this.execute_grep_search(cx);
            } else if matches!(event, InputEvent::Change)
                && matches!(this.modal, ActiveModal::CloneRepo(_))
            {
                cx.notify();
            }
        }),
    );
    subscriptions.push(
        cx.subscribe(modal_input_2, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && matches!(this.modal, ActiveModal::CloneRepo(_))
            {
                cx.notify();
            }
        }),
    );
    subscriptions.push(
        cx.subscribe(modal_input_3, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let ActiveModal::CloneRepo(st) = &mut this.modal
            {
                if st.step == CloneStep::LocalDirectory {
                    st.dir_name_auto = false;
                }
                cx.notify();
            }
        }),
    );
    subscriptions.push(cx.subscribe_in(
        code_editor_input,
        window,
        |this, _input, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                this.on_file_compare_full_editor_changed(window, cx);
                cx.notify();
            }
        },
    ));
    subscriptions.push(cx.subscribe_in(
        file_compare_line_input,
        window,
        |this, _input, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.on_file_compare_inline_line_changed(window, cx),
            InputEvent::PressEnter { .. } => this.on_file_compare_inline_enter(window, cx),
            _ => {}
        },
    ));

    subscriptions
}

/// Opens initial CLI repo, previously open tabs, or the top saved repository on startup.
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
    let open_list = app.settings.open_tabs.clone();
    if let Some(first) = open_list.first() {
        app.selected_repo_path = Some(first.clone());
    }
    for p in open_list {
        let _ = app.open_repository_path(p, cx);
    }
    if app.tabs.is_empty() && app.active_jobs == 0 {
        if let Some(first_saved) = app.settings.ordered_repos().first() {
            app.selected_repo_path = Some(first_saved.path.clone());
            let _ = app.open_repository_path(first_saved.path.clone(), cx);
        } else if let Ok(cwd) = std::env::current_dir() {
            let _ = app.open_repository_path(cwd, cx);
        }
    }
}
