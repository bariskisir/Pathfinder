use super::scroll_sync::{cached_split_doc, compute_split_scroll_extents, sync_scroll_offsets};
use super::viewport_render::render_visible_split_viewport;
use super::{PendingSplitScroll, SplitDiffConfig};
use crate::state::PathFinderApp;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use crate::ui::views::estimate_split_cols;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Div, Element, ElementId, Entity,
    GlobalElementId, Hitbox, InspectorElementId, InteractiveElement, LayoutId, Pixels, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, size,
};
use pathfinder_git::FileDiff;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

pub(crate) struct SplitViewportFrameState {
    root: Option<AnyElement>,
}

/// Custom virtualized GPUI element rendering zero-gap side-by-side diffs with live
/// pane-width word wrapping, horizontal + vertical scroll, piecewise-linear scroll sync,
/// and GPU Bezier connectors.
pub(crate) struct SplitDiffViewport {
    id: ElementId,
    base: Stateful<Div>,
    app: Entity<PathFinderApp>,
    file_diff: FileDiff,
    selected_lines: HashSet<(usize, usize)>,
    truncated_notice: Option<String>,
    cfg: SplitDiffConfig,
    scroll_handle: VirtualListScrollHandle,
    pending_scroll: Option<Rc<Cell<Option<PendingSplitScroll>>>>,
}

impl SplitDiffViewport {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        id: ElementId,
        app: Entity<PathFinderApp>,
        file_diff: FileDiff,
        selected_lines: HashSet<(usize, usize)>,
        truncated_notice: Option<String>,
        cfg: SplitDiffConfig,
        scroll_handle: VirtualListScrollHandle,
        pending_scroll: Option<Rc<Cell<Option<PendingSplitScroll>>>>,
    ) -> Self {
        let base = div()
            .id(id.clone())
            .size_full()
            .overflow_scroll()
            .track_scroll(scroll_handle.base_handle());
        Self {
            id,
            base,
            app,
            file_diff,
            selected_lines,
            truncated_notice,
            cfg,
            scroll_handle,
            pending_scroll,
        }
    }
}

impl Element for SplitDiffViewport {
    type RequestLayoutState = SplitViewportFrameState;
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = self.base.interactivity().request_layout(
            global_id,
            inspector_id,
            window,
            cx,
            |style, window, cx| window.request_layout(style, None, cx),
        );
        (layout_id, SplitViewportFrameState { root: None })
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (show_ln, live_wrap) = self.app.read_with(cx, |a, _| {
            (
                a.settings.show_line_numbers,
                if self.cfg.sync_wrap_from_settings {
                    a.settings.diff_word_wrap
                } else {
                    self.cfg.word_wrap
                },
            )
        });
        let (vw, vh) = (
            f32::from(bounds.size.width).max(200.0),
            f32::from(bounds.size.height).max(40.0),
        );
        let cols = estimate_split_cols(vw, show_ln, self.cfg.line_no_w, DIFF_GUTTER_WIDTH);
        let doc = cached_split_doc(
            global_id.unwrap(),
            &self.file_diff,
            self.cfg.is_wt,
            &self.selected_lines,
            &self.truncated_notice,
            cols,
            live_wrap,
            window,
        );
        let (extra_x, eff_vh) = compute_split_scroll_extents(
            vw,
            vh,
            show_ln,
            self.cfg.line_no_w,
            DIFF_GUTTER_WIDTH,
            live_wrap,
            doc.max_content_px,
        );
        let (scroll_x, scroll_y) = sync_scroll_offsets(
            self.scroll_handle.base_handle(),
            self.pending_scroll.as_ref(),
            &doc,
            extra_x,
            eff_vh,
        );
        let content_size = size(px(vw + extra_x), px(doc.total_height.max(eff_vh)));

        self.base.interactivity().prepaint(
            global_id,
            inspector_id,
            bounds,
            content_size,
            window,
            cx,
            |_, _, hitbox, window, cx| {
                let mut root = self.app.update(cx, |this, cx| {
                    render_visible_split_viewport(
                        &doc, scroll_x, scroll_y, eff_vh, live_wrap, show_ln, &self.cfg, this, cx,
                    )
                });
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    let avail = size(
                        AvailableSpace::Definite(bounds.size.width),
                        AvailableSpace::Definite(px(eff_vh)),
                    );
                    root.layout_as_root(avail, window, cx);
                    root.prepaint_at(bounds.origin, window, cx);
                });
                layout.root = Some(root);
                hitbox
            },
        )
    }

    fn paint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.base.interactivity().paint(
            global_id,
            inspector_id,
            bounds,
            hitbox.as_ref(),
            window,
            cx,
            |_, window, cx| {
                if let Some(root) = &mut layout.root {
                    root.paint(window, cx);
                }
            },
        );
    }
}
