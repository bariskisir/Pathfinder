mod compute;

pub use compute::{compute_conflict_overview_ruler, compute_diff_overview_ruler};

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, relative,
};
use pathfinder_core::PathFinderPalette;

pub(crate) const OVERVIEW_RULER_WIDTH: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverviewMarkerKind {
    Added,
    Removed,
    Modified,
    ConflictUnresolved,
    ConflictResolved,
}

impl OverviewMarkerKind {
    pub(super) fn priority(self) -> u8 {
        match self {
            Self::ConflictUnresolved => 5,
            Self::Modified => 4,
            Self::Removed => 3,
            Self::Added => 2,
            Self::ConflictResolved => 1,
        }
    }

    pub fn color(self, p: &PathFinderPalette) -> Hsla {
        match self {
            Self::Added | Self::ConflictResolved => color_to_hsla(p.gutter_added),
            Self::Removed => color_to_hsla(p.gutter_deleted),
            Self::Modified => color_to_hsla(p.gutter_modified),
            Self::ConflictUnresolved => color_to_hsla(p.git_conflict),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverviewMarker {
    pub start_frac: f32,
    pub span_frac: f32,
    pub target_row: usize,
    pub change_idx: usize,
    pub kind: OverviewMarkerKind,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverviewRulerModel {
    pub total_rows: usize,
    pub markers: Vec<OverviewMarker>,
}

/// Renders the vertical change/conflict overview ruler adjacent to the scrollbar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_overview_ruler<F>(
    ruler_id: &'static str,
    marker_prefix: &'static str,
    model: &OverviewRulerModel,
    active_change_idx: Option<usize>,
    p: &PathFinderPalette,
    on_select: F,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut PathFinderApp, usize, usize, &mut Context<PathFinderApp>) + Copy + 'static,
{
    let mut track = div()
        .id(ruler_id)
        .debug_selector(move || ruler_id.to_string())
        .relative()
        .w(px(OVERVIEW_RULER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(color_to_hsla(p.panel_bg))
        .border_l_1()
        .border_color(color_to_hsla(p.border))
        .overflow_hidden();

    for (idx, marker) in model.markers.iter().enumerate() {
        let is_active = active_change_idx == Some(marker.change_idx);
        let top_frac = marker.start_frac.clamp(0.0, 0.985);
        let span_frac = marker.span_frac.clamp(0.0, 1.0 - top_frac);
        let target_row = marker.target_row;
        let change_idx = marker.change_idx;
        let color = marker.kind.color(p);
        let inset = if is_active { 1.0 } else { 2.0 };
        let sel_id = format!("{marker_prefix}-{idx}");

        track = track.child(
            div()
                .id(SharedString::from(sel_id.clone()))
                .debug_selector(move || sel_id.clone())
                .absolute()
                .top(relative(top_frac))
                .h(relative(span_frac))
                .min_h(px(4.0))
                .left(px(inset))
                .right(px(inset))
                .rounded(px(1.5))
                .bg(color)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    on_select(this, target_row, change_idx, cx);
                })),
        );
    }

    track
}
