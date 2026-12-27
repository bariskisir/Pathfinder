#[path = "render/bezier.rs"]
mod bezier;
#[path = "render/block_push.rs"]
mod block_push;
mod builder;
#[path = "render/buttons.rs"]
mod buttons;
#[path = "render/cells.rs"]
mod cells;
#[path = "render/element.rs"]
mod element;
mod hunk_slice;
mod model;
mod palette;
mod scroll_sync;
#[cfg(test)]
#[path = "../../../../tests/app/unit/split_diff.rs"]
mod tests;
#[path = "render/viewport_render.rs"]
mod viewport_render;

pub(crate) use element::SplitDiffViewport;
pub(crate) use model::count_split_blocks;
pub(crate) use viewport_render::render_inline_line_input;

use crate::git::{DiffScope, FileDiff};
use crate::state::{DiffExpandTarget, PathFinderApp};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{Context, ElementId, ScrollStrategy};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitScrollTarget {
    Top,
    Line(usize, u32, bool),
    Hunk(usize),
    Block(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingSplitScroll {
    pub target: SplitScrollTarget,
    pub strategy: ScrollStrategy,
}

#[derive(Clone)]
pub(crate) struct SplitDiffConfig {
    pub prefix: &'static str,
    pub file_path: String,
    pub scope: DiffScope,
    pub interactive: bool,
    pub is_wt: bool,
    pub is_staged: bool,
    pub is_file_compare: bool,
    pub expand_target: Option<DiffExpandTarget>,
    pub can_edit_right: bool,
    pub editing_right_line: Option<usize>,
    pub word_wrap: bool,
    pub sync_wrap_from_settings: bool,
    pub active_change_idx: Option<usize>,
    pub line_no_w: f32,
}

impl SplitDiffViewport {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        id: ElementId,
        app: gpui_kit::Entity<PathFinderApp>,
        file_diff: FileDiff,
        selected_lines: HashSet<(usize, usize)>,
        truncated_notice: Option<String>,
        cfg: SplitDiffConfig,
        scroll_handle: VirtualListScrollHandle,
        pending_scroll: Option<Rc<Cell<Option<PendingSplitScroll>>>>,
    ) -> Self {
        use gpui_kit::{InteractiveElement as _, StatefulInteractiveElement as _, Styled as _};
        let base =
            gpui_kit::div().id(id.clone()).size_full().overflow_scroll().track_scroll(scroll_handle.base_handle());
        Self { id, base, app, file_diff, selected_lines, truncated_notice, cfg, scroll_handle, pending_scroll }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_zero_gap_split_diff(
    id: impl Into<ElementId>,
    file_diff: &FileDiff,
    selected_lines: &HashSet<(usize, usize)>,
    truncated_notice: Option<String>,
    cfg: SplitDiffConfig,
    scroll_handle: VirtualListScrollHandle,
    pending_scroll: Option<Rc<Cell<Option<PendingSplitScroll>>>>,
    cx: &mut Context<PathFinderApp>,
) -> SplitDiffViewport {
    SplitDiffViewport::new(
        id.into(),
        cx.entity(),
        file_diff.clone(),
        selected_lines.clone(),
        truncated_notice,
        cfg,
        scroll_handle,
        pending_scroll,
    )
}
