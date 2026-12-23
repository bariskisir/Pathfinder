use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp, RevisionPicker};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::log_graph::{CommitGraphRowParams, render_commit_graph_row};
use gpui_kit::component::{scroll::ScrollableElement, v_virtual_list};
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px, size};
use std::rc::Rc;

pub(super) fn render(
    app: &PathFinderApp,
    picker: &RevisionPicker,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let panel = div()
        .id("revision-list")
        .debug_selector(|| "revision-list".into())
        .relative()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .bg(color_to_hsla(p.editor_bg))
        .border_1()
        .border_color(color_to_hsla(p.border))
        .overflow_hidden();
    let status = if let Some(err) = &picker.error {
        Some(err.clone())
    } else if picker.loading && picker.visible.is_empty() {
        Some(app.t("common.loading").to_owned())
    } else if picker.invalid_pattern {
        Some(app.t("integration.invalid_regex").to_owned())
    } else if picker.visible.is_empty() {
        Some(app.t("changes.find_no_matches").to_owned())
    } else {
        None
    };
    if let Some(label) = status {
        return panel
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .text_color(color_to_hsla(p.muted_fg))
            .child(label);
    }

    let height = 24. * app.settings.ui_scale_factor();
    let sizes = Rc::new(vec![size(px(0.), px(height)); picker.visible.len()]);
    let list = v_virtual_list(cx.entity(), "revision-history", sizes, move |app, range, _, cx| {
        let ActiveModal::Integration(picker) = &app.modal else { return vec![] };
        let ahead = app.active_tab().map_or(0, |t| t.status.branch.ahead);
        range
            .filter_map(|idx| {
                let row = picker.row(idx)?;
                Some(render_commit_graph_row(
                    CommitGraphRowParams {
                        row_id_prefix: "revision",
                        idx,
                        row,
                        is_selected: picker.selection == Some(idx),
                        ahead_count: ahead,
                        row_height: height,
                        focused_pane: None,
                        date_fmt: &app.settings.date_format,
                        time_fmt: &app.settings.time_format,
                        verbose_dates: app.settings.verbose_dates,
                        palette: &app.palette,
                    },
                    cx,
                ))
            })
            .collect()
    })
    .track_scroll(&app.revision_scroll);
    panel.child(list).vertical_scrollbar(&app.revision_scroll)
}
