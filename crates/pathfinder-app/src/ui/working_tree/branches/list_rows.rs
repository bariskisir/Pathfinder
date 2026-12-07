use super::local_row::render_local_branch_row;
use super::rows::{
    render_branch_folder_row, render_head_row, render_remote_branch_row, render_section_header_row,
    render_tag_row,
};
use crate::state::{BranchListRow, PathFinderApp};
use gpui_kit::{Context, IntoElement};
use pathfinder_core::Perspective;
use std::ops::Range;

/// Builds the visible slice of collapsible Branches & Tags tree rows.
/// In `Perspective::LogGraph`, ref rows include filter checkboxes.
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
    let mut local_ord = rows[..range.start.min(rows.len())]
        .iter()
        .filter(|r| matches!(r, BranchListRow::LocalBranch { .. }))
        .count();
    let mut remote_ord = rows[..range.start.min(rows.len())]
        .iter()
        .filter(|r| matches!(r, BranchListRow::RemoteBranch { .. }))
        .count();
    let mut tag_ord = rows[..range.start.min(rows.len())]
        .iter()
        .filter(|r| matches!(r, BranchListRow::Tag { .. }))
        .count();

    let mut out = Vec::with_capacity(end.saturating_sub(range.start));
    for (idx, row) in rows.iter().enumerate().take(end).skip(range.start) {
        let el = match row {
            BranchListRow::Head { short_hash } => {
                render_head_row(short_hash, chk("HEAD"), &p, cx).into_any_element()
            }
            BranchListRow::SectionHeader {
                kind,
                label,
                subtitle,
                count,
                expanded,
            } => render_section_header_row(
                idx,
                kind,
                label,
                subtitle.as_deref(),
                *count,
                *expanded,
                &p,
                cx,
            )
            .into_any_element(),
            BranchListRow::Folder {
                key,
                label,
                depth,
                expanded,
            } => render_branch_folder_row(idx, key, label, *depth, *expanded, &p, cx)
                .into_any_element(),
            BranchListRow::LocalBranch {
                name,
                display_name,
                depth,
                is_current,
                upstream,
                ahead,
                behind,
            } => {
                let ord = local_ord;
                local_ord += 1;
                render_local_branch_row(
                    ord,
                    name,
                    display_name,
                    *depth,
                    *is_current,
                    upstream.as_deref(),
                    *ahead,
                    *behind,
                    selected_branch == Some(name.as_str()),
                    chk(name),
                    &p,
                    cx,
                )
                .into_any_element()
            }
            BranchListRow::RemoteBranch {
                name,
                display_name,
                depth,
            } => {
                let ord = remote_ord;
                remote_ord += 1;
                render_remote_branch_row(
                    ord,
                    name,
                    display_name,
                    *depth,
                    selected_branch == Some(name.as_str()),
                    chk(name),
                    &p,
                    cx,
                )
                .into_any_element()
            }
            BranchListRow::Tag {
                name,
                display_name,
                depth,
            } => {
                let ord = tag_ord;
                tag_ord += 1;
                render_tag_row(
                    ord,
                    name,
                    display_name,
                    *depth,
                    selected_tag == Some(name.as_str()),
                    chk(name),
                    &p,
                    cx,
                )
                .into_any_element()
            }
        };
        out.push(el);
    }
    out
}
