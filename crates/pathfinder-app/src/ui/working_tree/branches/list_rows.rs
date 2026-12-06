use super::local_row::render_local_branch_row;
use super::rows::{render_remote_branch_row, render_tag_row};
use crate::state::{BranchListRow, PathFinderApp};
use gpui_kit::{Context, IntoElement};
use pathfinder_core::Perspective;
use std::ops::Range;

/// Builds the visible slice of branch / tag rows; in the Log Graph perspective every row
/// carries a checkbox that selects the refs the commit graph is built from.
pub(super) fn build_branch_rows(
    this: &PathFinderApp,
    range: Range<usize>,
    rows: &[BranchListRow],
    cx: &mut Context<PathFinderApp>,
) -> Vec<gpui_kit::AnyElement> {
    let p = this.palette.clone();
    let (selected_branch, selected_tag) = this
        .active_tab()
        .map(|t| (t.selected_branch.as_deref(), t.selected_tag.as_deref()))
        .unwrap_or((None, None));
    let show_checks = this.perspective == Perspective::LogGraph;
    let checked: &[String] = if show_checks {
        this.active_tab()
            .map(|t| t.log_checked_refs.as_slice())
            .unwrap_or(&[])
    } else {
        &[]
    };
    let chk = |n: &str| show_checks.then(|| checked.iter().any(|c| c == n));

    let end = range.end.min(rows.len());
    let mut out = Vec::with_capacity(end.saturating_sub(range.start));
    for (idx, row) in rows.iter().enumerate().take(end).skip(range.start) {
        let el = match row {
            BranchListRow::LocalBranch {
                name,
                is_current,
                ahead,
                behind,
            } => render_local_branch_row(
                idx,
                name,
                *is_current,
                *ahead,
                *behind,
                selected_branch == Some(name.as_str()),
                chk(name),
                &p,
                cx,
            )
            .into_any_element(),
            BranchListRow::RemoteBranch { name } => render_remote_branch_row(
                idx,
                name,
                selected_branch == Some(name.as_str()),
                chk(name),
                &p,
                cx,
            )
            .into_any_element(),
            BranchListRow::Tag { name } => render_tag_row(
                idx,
                name,
                selected_tag == Some(name.as_str()),
                chk(name),
                &p,
                cx,
            )
            .into_any_element(),
        };
        out.push(el);
    }
    out
}
