use crate::foundation::{Catalog, DiffViewMode, PathFinderPalette};
use crate::git::{CommitEntry, CommitFileChange, CommitSignatureInfo, FileDiff};
use crate::state::{LogRefScope, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::changes::underlined_toggle;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Pixels, Size, Styled, div,
    prelude::FluentBuilder as _, px, rems,
};
use std::rc::Rc;

pub(super) struct LogSnapshot {
    pub(super) loaded_count: usize,
    pub(super) page_offset: usize,
    pub(super) has_more: bool,
    pub(super) loading_more: bool,
    pub(super) loading_commit: bool,
    pub(super) commit_diff_loading: bool,
    pub(super) row_sizes: Rc<Vec<Size<Pixels>>>,
    pub(super) scroll_handle: VirtualListScrollHandle,
    pub(super) commit_diff_scroll: VirtualListScrollHandle,
    pub(super) selected_hash: Option<String>,
    pub(super) selected_commit: Option<CommitEntry>,
    pub(super) commit_sig: Option<CommitSignatureInfo>,
    pub(super) commit_note: Option<String>,
    pub(super) commit_files: Rc<Vec<CommitFileChange>>,
    pub(super) commit_diffs: Rc<Vec<FileDiff>>,
    pub(super) selected_file_idx: usize,
    pub(super) first_parent: bool,
    pub(super) date_order: bool,
    pub(super) ref_scope: LogRefScope,
}

pub(super) fn extract(app: &PathFinderApp) -> LogSnapshot {
    app.active_tab()
        .map(|t| {
            let selected_commit = t
                .selected_commit_hash
                .as_deref()
                .and_then(|h| t.log_graph.iter().find(|r| r.commit.hash == h))
                .map(|r| r.commit.clone());
            LogSnapshot {
                loaded_count: t.log_graph.len(),
                page_offset: t.log_page_offset,
                has_more: t.log_has_more,
                loading_more: t.log_loading_more,
                loading_commit: t.loading_commit_hash.is_some(),
                commit_diff_loading: t.commit_diff_loading,
                row_sizes: t.log_row_sizes.clone(),
                scroll_handle: t.log_scroll_handle.clone(),
                commit_diff_scroll: t.commit_diff_scroll_handle.clone(),
                selected_hash: t.selected_commit_hash.clone(),
                selected_commit,
                commit_sig: t.selected_commit_sig.clone(),
                commit_note: t.selected_commit_note.clone(),
                commit_files: t.selected_commit_files.clone(),
                commit_diffs: t.selected_commit_diffs.clone(),
                selected_file_idx: t.selected_commit_file_idx,
                first_parent: t.log_first_parent,
                date_order: t.log_date_order,
                ref_scope: t.log_ref_scope.clone(),
            }
        })
        .unwrap_or_else(|| LogSnapshot {
            loaded_count: 0,
            page_offset: 0,
            has_more: false,
            loading_more: false,
            loading_commit: false,
            commit_diff_loading: false,
            row_sizes: Rc::new(Vec::new()),
            scroll_handle: VirtualListScrollHandle::new(),
            commit_diff_scroll: VirtualListScrollHandle::new(),
            selected_hash: None,
            selected_commit: None,
            commit_sig: None,
            commit_note: None,
            commit_files: Rc::new(Vec::new()),
            commit_diffs: Rc::new(Vec::new()),
            selected_file_idx: 0,
            first_parent: false,
            date_order: false,
            ref_scope: LogRefScope::AllRefs,
        })
}

pub(super) fn diff_title(
    active_diff: Option<&FileDiff>,
    selected_cf: Option<&CommitFileChange>,
    cat: &crate::foundation::Catalog,
) -> String {
    use crate::ui::views::truncate_header_path;
    match (active_diff, selected_cf) {
        (Some(fd), Some(cf)) => {
            let short = truncate_header_path(fd.display_path(), 48);
            cat.tf("changes.of_file", &[("file", &short), ("state", cf.status.label())])
        }
        (Some(fd), None) => {
            let short = truncate_header_path(fd.display_path(), 48);
            let st = if fd.is_new_file {
                "Added"
            } else if fd.is_deleted_file {
                "Deleted"
            } else if fd.is_renamed {
                "Renamed"
            } else {
                "Modified"
            };
            cat.tf("changes.of_file", &[("file", &short), ("state", st)])
        }
        _ => cat.t("pane.changes").to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_diff_right_controls(
    active_diff: Option<&FileDiff>,
    diff_mode: DiffViewMode,
    diff_compact: bool,
    word_wrap: bool,
    ignore_ws: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let border = color_to_hsla(p.border);
    div()
        .flex()
        .items_center()
        .gap(px(3.0))
        .when_some(active_diff.map(|d| (d.additions, d.deletions)), |el, (a, d)| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.0))
                    .pr(px(4.0))
                    .text_size(rems(0.6875))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(div().text_color(color_to_hsla(p.git_added)).child(format!("+{a}")))
                    .child(div().text_color(color_to_hsla(p.git_deleted)).child(format!("-{d}"))),
            )
            .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        })
        .child(underlined_toggle(
            "lg-diff-unified",
            cat.t("changes.unified").to_string(),
            diff_mode == DiffViewMode::Unified,
            p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Unified, cx)),
        ))
        .child(underlined_toggle(
            "lg-diff-split",
            cat.t("changes.side_by_side").to_string(),
            diff_mode == DiffViewMode::Split,
            p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Split, cx)),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "lg-diff-compact",
            cat.t("changes.compact").to_string(),
            diff_compact,
            p,
            cx,
            Box::new(PathFinderApp::toggle_diff_compact),
        ))
        .child(underlined_toggle(
            "lg-diff-wrap",
            cat.t("changes.word_wrap").to_string(),
            word_wrap,
            p,
            cx,
            Box::new(PathFinderApp::toggle_diff_word_wrap),
        ))
        .child(underlined_toggle(
            "lg-diff-ws",
            cat.t("changes.ignore_ws").to_string(),
            ignore_ws,
            p,
            cx,
            Box::new(PathFinderApp::toggle_ignore_whitespace),
        ))
        .into_any_element()
}
