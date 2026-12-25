use super::super::{chrome, dialogs, root_actions, root_nav_actions, views};
use super::chrome::render_detached_inspector_chrome;
use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, AnyWindowHandle, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, prelude::FluentBuilder as _,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailWindowSlot {
    Inspector,
    SpecialView,
}

pub(crate) fn render_detail_slot_content(
    app: &mut PathFinderApp,
    slot: DetailWindowSlot,
    p: &PathFinderPalette,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> (AnyElement, Option<AnyElement>) {
    let ctx_menu = window
        .is_window_active()
        .then(|| chrome::render_context_menu(app, window, cx))
        .flatten()
        .map(IntoElement::into_any_element);
    let body: AnyElement = match slot {
        DetailWindowSlot::Inspector => {
            let modal = app.modal.clone();
            let (hdr_title, _, inner) = dialogs::render_detached_inspector_body(app, modal, p, cx);
            render_detached_inspector_chrome(app, hdr_title, inner, p, cx)
        }
        DetailWindowSlot::SpecialView => {
            let inner = views::render_special_view(app, window, cx)
                .unwrap_or_else(|| div().size_full().into_any_element());
            let is_review_board =
                app.active_tab().is_some_and(|t| matches!(t.special_view, ActiveSpecialView::ReviewBoard(_)));
            let bottom_notification =
                (!is_review_board).then(|| chrome::render_bottom_notification_bar(app, window, cx)).flatten();
            let root = div()
                .id("detail-special-root")
                .key_context("PathfinderWorkspace")
                .size_full()
                .relative()
                .flex()
                .flex_col()
                .bg(color_to_hsla(p.editor_bg))
                .text_color(color_to_hsla(p.editor_fg))
                .child(inner)
                .when_some(bottom_notification, gpui_kit::ParentElement::child);
            let root = root_actions::wire_workspace_actions(root, cx);
            root_nav_actions::wire_navigation_actions(root, cx).into_any_element()
        }
    };
    (body, ctx_menu)
}

pub(crate) fn inspector_slot_key(app: &PathFinderApp) -> Option<String> {
    match &app.modal {
        ActiveModal::CommitInspector { hash, .. } => Some(format!("commit:{hash}")),
        ActiveModal::StashInspector { selector, .. } => Some(format!("stash:{selector}")),
        _ => None,
    }
}

pub(crate) fn special_view_slot_key(app: &PathFinderApp) -> Option<String> {
    let tab = app.active_tab()?;
    match &tab.special_view {
        ActiveSpecialView::FileCompare { path, scope, .. } => Some(format!("fc:{path}:{scope:?}")),
        ActiveSpecialView::Blame { path, revision, .. } => Some(format!("blame:{path}:{revision:?}")),
        ActiveSpecialView::ConflictSolver(doc) => Some(format!("conflict:{}", doc.path)),
        ActiveSpecialView::IndexEditor { path, .. } => Some(format!("index:{path}")),
        ActiveSpecialView::FileHistory { path, .. } => Some(format!("fh:{path}")),
        ActiveSpecialView::GrepSearch { .. } => Some("grep".to_string()),
        ActiveSpecialView::InteractiveRebase { base_ref, .. } => Some(format!("rebase:{base_ref}")),
        ActiveSpecialView::Reflog { .. } => Some("reflog".to_string()),
        ActiveSpecialView::CompareDiff { base_ref, target_ref, .. } => {
            Some(format!("cmp:{base_ref}:{target_ref}"))
        }
        ActiveSpecialView::Investigate { query, .. } => Some(format!("investigate:{}", query.path)),
        ActiveSpecialView::ReviewBoard(_) => Some("review-board".to_string()),
        ActiveSpecialView::None => None,
    }
}

#[derive(Default)]
pub(crate) struct DetachedSlotState {
    pub handle: Option<AnyWindowHandle>,
    pub opening: bool,
    pub last_key: Option<String>,
}

pub(crate) struct DetailWindowsState {
    pub enabled: bool,
    pub main_window: Option<AnyWindowHandle>,
    pub inspector: DetachedSlotState,
    pub special_view: DetachedSlotState,
    pub focus_inspector: bool,
    pub focus_special_view: bool,
    pub special_view_focus: FocusHandle,
}

impl DetailWindowsState {
    pub(crate) fn new(window: &Window, cx: &mut Context<PathFinderApp>) -> Self {
        Self {
            enabled: !cfg!(any(test, feature = "test-support")),
            main_window: Some(window.window_handle()),
            inspector: DetachedSlotState::default(),
            special_view: DetachedSlotState::default(),
            focus_inspector: false,
            focus_special_view: false,
            special_view_focus: cx.focus_handle(),
        }
    }

    pub(crate) fn slot_mut(&mut self, slot: DetailWindowSlot) -> &mut DetachedSlotState {
        match slot {
            DetailWindowSlot::Inspector => &mut self.inspector,
            DetailWindowSlot::SpecialView => &mut self.special_view,
        }
    }
}
