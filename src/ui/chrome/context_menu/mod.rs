mod commit_entries;
mod commit_extra;
#[path = "files/dir_entries.rs"]
mod dir_entries;
pub(super) use entries::build_context_entries;
mod entries;
#[path = "files/file_entries.rs"]
mod file_entries;
#[path = "files/file_extra.rs"]
mod file_extra;
#[path = "repositories/local_branch.rs"]
mod local_branch;
mod popup_render;
mod popup_scroll;
#[path = "repositories/remote_branch.rs"]
mod remote_branch;
#[path = "repositories/repo_entries.rs"]
mod repo_entries;
#[path = "repositories/repo_extra.rs"]
mod repo_extra;
mod saved_file_filters;
#[path = "files/section_and_commit_file.rs"]
mod section_and_commit_file;
mod stash_blame;
#[path = "repositories/tag_entries.rs"]
mod tag_entries;
#[path = "repositories/worktree_entries.rs"]
mod worktree_entries;

use crate::state::PathFinderApp;
use crate::ui::widgets::AppActionFn;
use gpui_kit::{Anchor, Context, IntoElement, ParentElement, Window, anchored, deferred, px};

pub(super) const CTX_ITEM_HEIGHT: f32 = 24.0;
pub(super) const CTX_HEADER_HEIGHT: f32 = 22.0;
pub(super) const CTX_SEP_HEIGHT: f32 = 7.0;
pub(super) const CTX_SCROLL_BTN_HEIGHT: f32 = 22.0;
pub(super) const CTX_CHROME_PADDING: f32 = 10.0;
pub(super) const CTX_SCROLL_STEP: usize = 3;

pub(super) enum CtxEntry {
    Header(String),
    GroupLabel(String),
    Item {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        danger: bool,
        indent: bool,
        action: AppActionFn,
    },
    Submenu {
        id: String,
        label: String,
        items: Vec<CtxEntry>,
    },
    Separator,
}

impl CtxEntry {
    pub(super) fn height(&self) -> f32 {
        match self {
            CtxEntry::Header(_) => CTX_HEADER_HEIGHT,
            CtxEntry::GroupLabel(_) | CtxEntry::Item { .. } | CtxEntry::Submenu { .. } => CTX_ITEM_HEIGHT,
            CtxEntry::Separator => CTX_SEP_HEIGHT,
        }
    }

    pub(super) fn is_separator(&self) -> bool {
        matches!(self, CtxEntry::Separator)
    }
}

pub(super) fn citem(
    id: impl Into<String>,
    label: impl Into<String>,
    danger: bool,
    action: AppActionFn,
) -> CtxEntry {
    CtxEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: String::new(),
        enabled: true,
        danger,
        indent: false,
        action,
    }
}

pub(super) fn citem_indented(id: impl Into<String>, label: impl Into<String>, action: AppActionFn) -> CtxEntry {
    CtxEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: String::new(),
        enabled: true,
        danger: false,
        indent: true,
        action,
    }
}

pub(super) fn citem_ext(
    id: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
    enabled: bool,
    danger: bool,
    action: AppActionFn,
) -> CtxEntry {
    CtxEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: shortcut.into(),
        enabled,
        danger,
        indent: false,
        action,
    }
}

pub(super) fn csubmenu(id: impl Into<String>, label: impl Into<String>, items: Vec<CtxEntry>) -> CtxEntry {
    CtxEntry::Submenu { id: id.into(), label: label.into(), items }
}

pub(super) fn truncate_str(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

pub fn render_context_menu(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<impl IntoElement + use<>> {
    let state = app.context_menu.clone()?;
    let anchor_x = f32::from(state.position.x);
    let entries = entries::build_context_entries(app, state.target);
    let list = popup_render::render_popup_list(app, entries, anchor_x, window, cx);

    Some(
        deferred(
            anchored()
                .position(state.position)
                .anchor(Anchor::TopLeft)
                .snap_to_window_with_margin(px(8.0))
                .child(list),
        )
        .with_priority(20),
    )
}
