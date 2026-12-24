use crate::foundation::Perspective;
use crate::state::{FocusedPane, PathFinderApp};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn set_perspective(&mut self, perspective: Perspective, cx: &mut Context<Self>) {
        if perspective == Perspective::Agents
            && self.perspective != perspective
            && let Some(tab) = self.active_tab_mut()
        {
            tab.checked_worktrees = None;
        }
        self.perspective = perspective;
        self.focused_pane = match perspective {
            Perspective::WorkingTree | Perspective::Review => FocusedPane::Files,
            Perspective::Workflow => FocusedPane::WorkflowGraph,
            Perspective::LogGraph | Perspective::Agents => FocusedPane::LogGraph,
        };
        self.settings.default_perspective = perspective;
        self.dismiss_popups();
        if let Some(tab) = self.active_tab_mut() {
            tab.release_inactive_perspective_data(perspective);
        }
        self.persist_settings();
        if self.active_tab().is_some() {
            match perspective {
                Perspective::WorkingTree | Perspective::Review => {
                    self.reload_active_diff_async(cx);
                    self.refresh_active_repo_with_recount(false, cx);
                }
                Perspective::LogGraph | Perspective::Agents => {
                    self.load_log_page_async(0, cx);
                }
                Perspective::Workflow => {
                    self.reload_active_diff_async(cx);
                    self.load_log_page_async(0, cx);
                }
            }
        }
        cx.notify();
    }
}
