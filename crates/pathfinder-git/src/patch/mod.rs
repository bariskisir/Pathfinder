mod format;

use crate::diff::{DiffLineKind, FileDiff};
use crate::error::{GitError, GitResult};
use format::{append_hunk_raw, build_file_header};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartialPatchAction {
    /// Forward patch applied to index (`git apply --cached --unidiff-zero`) from WorkingTree vs Index diff.
    Stage,
    /// Reverse patch applied to index (`git apply --cached --reverse --unidiff-zero`) from Index vs HEAD diff.
    Unstage,
    /// Reverse patch applied to working tree (`git apply --reverse --unidiff-zero`) from WorkingTree vs Index diff.
    Discard,
}

/// Builds a unified diff patch targeting a single hunk of `file_diff`.
pub fn build_hunk_patch(file_diff: &FileDiff, hunk_idx: usize) -> GitResult<String> {
    let hunk = file_diff
        .hunks
        .get(hunk_idx)
        .ok_or_else(|| GitError::InvalidPatch(format!("hunk index {hunk_idx} out of range")))?;
    let mut out = build_file_header(file_diff, file_diff.is_new_file, file_diff.is_deleted_file);
    append_hunk_raw(&mut out, hunk);
    Ok(out)
}

/// Builds a mathematically exact unified diff patch for an arbitrary subset of
/// addition/deletion lines within a single hunk (Index Editor & Changes View).
pub fn build_lines_patch(
    file_diff: &FileDiff,
    hunk_idx: usize,
    selected_line_indices: &[usize],
    action: PartialPatchAction,
) -> GitResult<String> {
    let hunk = file_diff
        .hunks
        .get(hunk_idx)
        .ok_or_else(|| GitError::InvalidPatch(format!("hunk index {hunk_idx} out of range")))?;

    let selected: HashSet<usize> = selected_line_indices.iter().copied().collect();
    if selected.is_empty() {
        return Err(GitError::InvalidPatch(
            "no lines selected for partial patch".to_string(),
        ));
    }

    let mut body_lines: Vec<String> = Vec::with_capacity(hunk.lines.len());
    let mut old_count: u32 = 0;
    let mut new_count: u32 = 0;
    let mut has_effective_change = false;
    let mut last_emitted_kind: Option<DiffLineKind> = None;

    for (idx, line) in hunk.lines.iter().enumerate() {
        let is_selected = selected.contains(&idx);
        let eol = if line.has_cr { "\r\n" } else { "\n" };
        match (action, line.kind) {
            (_, DiffLineKind::Context) => {
                body_lines.push(format!(" {}{eol}", line.content));
                old_count += 1;
                new_count += 1;
                last_emitted_kind = Some(DiffLineKind::Context);
            }
            (PartialPatchAction::Stage, DiffLineKind::Addition) => {
                if is_selected {
                    body_lines.push(format!("+{}{eol}", line.content));
                    new_count += 1;
                    has_effective_change = true;
                    last_emitted_kind = Some(DiffLineKind::Addition);
                } else {
                    last_emitted_kind = None;
                }
            }
            (PartialPatchAction::Stage, DiffLineKind::Deletion) => {
                if is_selected {
                    body_lines.push(format!("-{}{eol}", line.content));
                    old_count += 1;
                    has_effective_change = true;
                    last_emitted_kind = Some(DiffLineKind::Deletion);
                } else {
                    // Unselected deletion stays present in both index and patched index
                    body_lines.push(format!(" {}{eol}", line.content));
                    old_count += 1;
                    new_count += 1;
                    last_emitted_kind = Some(DiffLineKind::Context);
                }
            }
            (PartialPatchAction::Unstage | PartialPatchAction::Discard, DiffLineKind::Addition) => {
                if is_selected {
                    // Included as `+` so `--reverse` removes it from the target (index or working tree)
                    body_lines.push(format!("+{}{eol}", line.content));
                    new_count += 1;
                    has_effective_change = true;
                    last_emitted_kind = Some(DiffLineKind::Addition);
                } else {
                    // Unselected addition already exists in target and must remain untouched
                    body_lines.push(format!(" {}{eol}", line.content));
                    old_count += 1;
                    new_count += 1;
                    last_emitted_kind = Some(DiffLineKind::Context);
                }
            }
            (PartialPatchAction::Unstage | PartialPatchAction::Discard, DiffLineKind::Deletion) => {
                if is_selected {
                    // Included as `-` so `--reverse` restores it into the target
                    body_lines.push(format!("-{}{eol}", line.content));
                    old_count += 1;
                    has_effective_change = true;
                    last_emitted_kind = Some(DiffLineKind::Deletion);
                } else {
                    // Unselected deletion is absent from target; omit from reverse patch
                    last_emitted_kind = None;
                }
            }
            (_, DiffLineKind::NoNewline) => {
                if last_emitted_kind.is_some() {
                    body_lines.push(format!("{}\n", line.content));
                }
            }
        }
    }

    if !has_effective_change {
        return Err(GitError::InvalidPatch(
            "selected lines contain only unchanged context lines".to_string(),
        ));
    }

    let treat_as_new = file_diff.is_new_file && old_count == 0;
    let treat_as_deleted = file_diff.is_deleted_file && new_count == 0;
    let old_start = if treat_as_new {
        0
    } else {
        hunk.old_start.max(1)
    };
    let new_start = if treat_as_deleted {
        0
    } else {
        hunk.new_start.max(1)
    };

    let mut out = build_file_header(file_diff, treat_as_new, treat_as_deleted);
    out.push_str(&format!(
        "@@ -{},{} +{},{} @@\n",
        old_start, old_count, new_start, new_count
    ));
    for l in body_lines {
        out.push_str(&l);
    }
    Ok(out)
}
