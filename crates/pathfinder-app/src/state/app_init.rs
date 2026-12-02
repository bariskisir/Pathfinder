use crate::state::app_init_subs::register_app_subscriptions;
use crate::state::{ActiveModal, FocusedPane, PathFinderApp, UpdateUiState};
use crate::theme_bridge::{apply_appearance_preferences, apply_theme_preference};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext, Context, Window};
use pathfinder_core::{AppSettings, Catalog};
use pathfinder_git::{OutputLog, SystemGitRunner};
use std::path::PathBuf;

impl PathFinderApp {
    pub fn new(
        settings: AppSettings,
        settings_path: PathBuf,
        initial_repo: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let catalog = Catalog::load_default(&settings.language);
        let palette = apply_theme_preference(settings.theme, Some(window), cx);
        apply_appearance_preferences(
            settings.ui_font_size,
            settings.mono_font_size,
            settings.scrollbar_always_visible,
            cx,
        );
        let output_log = OutputLog::new();
        let (runner, git_installation) =
            SystemGitRunner::discover(settings.git_executable.clone(), output_log);
        let git_available = git_installation.is_available();
        let git_version = git_installation.version_display();

        let filter_ph = catalog.t("files.filter_placeholder").to_string();
        let branch_ph = catalog.t("branches.filter_placeholder").to_string();
        let log_ph = catalog.t("log.search_placeholder").to_string();
        let blame_ph = catalog.t("blame.filter_placeholder").to_string();
        let commit_ph = catalog.t("commit.placeholder").to_string();

        let file_filter_input = cx.new(|cx| InputState::new(window, cx).placeholder(filter_ph));
        let branch_filter_input = cx.new(|cx| InputState::new(window, cx).placeholder(branch_ph));
        let log_search_input = cx.new(|cx| InputState::new(window, cx).placeholder(log_ph));
        let blame_file_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(blame_ph));
        let commit_message_input =
            cx.new(|cx| TextareaState::new(window, cx).placeholder(commit_ph));
        let modal_input_1 = cx.new(|cx| InputState::new(window, cx));
        let modal_input_2 = cx.new(|cx| InputState::new(window, cx));
        let modal_input_3 = cx.new(|cx| InputState::new(window, cx));
        let pref_git_name_input = cx.new(|cx| InputState::new(window, cx));
        let pref_git_email_input = cx.new(|cx| InputState::new(window, cx));
        let pref_git_path_input = cx.new(|cx| InputState::new(window, cx));
        let code_editor_input = cx.new(|cx| TextareaState::new(window, cx));

        let subscriptions = register_app_subscriptions(
            &file_filter_input,
            &branch_filter_input,
            &blame_file_filter_input,
            &commit_message_input,
            &log_search_input,
            &modal_input_1,
            &modal_input_2,
            &modal_input_3,
            window,
            cx,
        );

        let default_perspective = settings.default_perspective;
        let auto_check_updates = settings.updates.auto_check_on_startup;
        let startup_modal = if git_available {
            ActiveModal::None
        } else {
            ActiveModal::GitMissing
        };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            modal_focus_handle: cx.focus_handle(),
            last_modal_open: false,
            file_selection_anchor: None,
            file_selection_cursor: None,
            settings,
            settings_path,
            catalog,
            palette,
            runner,
            git_installation,
            git_version,
            tabs: Vec::new(),
            active_tab_idx: 0,
            selected_repo_path: None,
            // Repositories start with their directory tree collapsed by default.
            active_repo_dirs_expanded: false,
            perspective: default_perspective,
            focused_pane: FocusedPane::Files,
            open_menu: None,
            menu_scroll_offset: 0,
            context_menu: None,
            context_menu_scroll_offset: 0,
            modal: startup_modal,
            update_state: UpdateUiState::Idle,
            toast: None,
            last_window_title: String::new(),
            active_jobs: 0,
            busy_label: None,
            refresh_gen: 0,
            diff_gen: 0,
            commit_gen: 0,
            log_page_gen: 0,
            journal_load_gen: 0,
            refresh_in_flight: false,
            last_watcher_refresh: None,
            last_bounds_save: None,
            file_filter_input,
            branch_filter_input,
            log_search_input,
            blame_file_filter_input,
            blame_files_scroll_handle: VirtualListScrollHandle::new(),
            blame_lines_scroll_handle: VirtualListScrollHandle::new(),
            file_compare_scroll_handle: VirtualListScrollHandle::new(),
            conflict_solver_scroll_handle: VirtualListScrollHandle::new(),
            prefs_scroll_handle: gpui_kit::ScrollHandle::new(),
            error_dialog_scroll_handle: gpui_kit::ScrollHandle::new(),
            last_viewport_width: 1200.0,
            conflict_current_idx: 0,
            conflict_overview_ruler: std::rc::Rc::new(
                crate::ui::views::overview_ruler::OverviewRulerModel::default(),
            ),
            commit_message_input,
            modal_input_1,
            modal_input_2,
            modal_input_3,
            pref_git_name_input,
            pref_git_email_input,
            pref_git_path_input,
            code_editor_input,
            _subscriptions: subscriptions,
        };

        if git_available {
            if let Some(p) = initial_repo {
                let _ = app.open_repository_path(p, cx);
            } else {
                let to_open = app.settings.open_tabs.clone();
                for p in to_open {
                    let _ = app.open_repository_path(p, cx);
                }
                if app.tabs.is_empty()
                    && app.active_jobs == 0
                    && let Ok(cwd) = std::env::current_dir()
                {
                    let _ = app.open_repository_path(cwd, cx);
                }
            }
        }

        if auto_check_updates && !cfg!(test) {
            app.check_for_updates_async(false, cx);
        }

        window.focus(&app.focus_handle, cx);
        app
    }
}
