use crate::foundation::Perspective;
use crate::state::{FocusedPane, PathFinderApp};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn set_perspective(&mut self, perspective: Perspective, cx: &mut Context<Self>) {
        self.maximized_pane = None;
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

impl PathFinderApp {
    pub(crate) fn pane_visible(&self, pane: FocusedPane) -> bool {
        let pv = &self.settings.pane_visibility;
        if matches!(self.perspective, Perspective::LogGraph | Perspective::Agents) {
            return match pane {
                FocusedPane::Repositories => pv.repositories,
                FocusedPane::Branches => pv.branches && self.perspective == Perspective::LogGraph,
                FocusedPane::Output => pv.output,
                FocusedPane::LogGraph | FocusedPane::CommitFiles | FocusedPane::CommitDiff => true,
                _ => false,
            };
        }
        match pane {
            FocusedPane::Repositories => pv.repositories,
            FocusedPane::Branches => pv.branches && self.perspective != Perspective::Review,
            FocusedPane::Files => pv.files,
            FocusedPane::Changes => pv.changes,
            FocusedPane::Journal => pv.journal,
            FocusedPane::Commit => pv.commit,
            FocusedPane::Output => pv.output,
            _ => false,
        }
    }

    pub(crate) fn can_manage_pane(&self) -> bool {
        self.active_tab().is_some()
            && self.perspective != Perspective::Workflow
            && self.pane_visible(self.maximized_pane.unwrap_or(self.focused_pane))
    }

    pub(crate) fn toggle_maximized_pane(&mut self, cx: &mut Context<Self>) {
        if self.maximized_pane.take().is_none() && self.can_manage_pane() {
            self.maximized_pane = Some(self.focused_pane);
        }
        cx.notify();
    }

    pub(crate) fn set_pane_visible(&mut self, pane: FocusedPane, visible: bool, cx: &mut Context<Self>) {
        self.maximized_pane = None;
        let pv = &mut self.settings.pane_visibility;
        let flag = match pane {
            FocusedPane::Repositories => &mut pv.repositories,
            FocusedPane::Branches => &mut pv.branches,
            FocusedPane::Files => &mut pv.files,
            FocusedPane::Changes => &mut pv.changes,
            FocusedPane::Journal => &mut pv.journal,
            FocusedPane::Commit => &mut pv.commit,
            FocusedPane::Output => &mut pv.output,
            _ => return,
        };
        *flag = visible;
        if matches!(self.perspective, Perspective::WorkingTree | Perspective::Review) {
            if visible && self.pane_visible(pane) {
                self.focused_pane = pane;
            } else if self.focused_pane == pane {
                self.focused_pane = [
                    FocusedPane::Files,
                    FocusedPane::Changes,
                    FocusedPane::Journal,
                    FocusedPane::Repositories,
                    FocusedPane::Branches,
                    FocusedPane::Commit,
                    FocusedPane::Output,
                ]
                .into_iter()
                .find(|&p| self.pane_visible(p))
                .unwrap_or_default();
            }
        }
        if matches!(self.perspective, Perspective::LogGraph | Perspective::Agents)
            && !self.pane_visible(self.focused_pane)
        {
            self.focused_pane = FocusedPane::LogGraph;
        }
        self.persist_settings();
        cx.notify();
    }
}
