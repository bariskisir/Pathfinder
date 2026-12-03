use super::{OverviewMarker, OverviewMarkerKind, OverviewRulerModel};
use pathfinder_git::{ConflictBlock, ConflictDocument, ConflictResolution, DiffLineKind, FileDiff};

const MAX_OVERVIEW_MARKERS: usize = 160;

struct RawBlock {
    start_row: usize,
    end_row: usize,
    change_idx: usize,
    kind: OverviewMarkerKind,
}

fn to_marker(b: RawBlock, total_f: f32) -> OverviewMarker {
    let start_frac = (b.start_row as f32 / total_f).clamp(0.0, 0.99);
    let span_rows = b.end_row.saturating_sub(b.start_row).max(1) as f32;
    let span_frac = (span_rows / total_f).clamp(0.0, 1.0 - start_frac);
    OverviewMarker {
        start_frac,
        span_frac,
        target_row: b.start_row,
        change_idx: b.change_idx,
        kind: b.kind,
    }
}

fn coalesce_blocks(raw: Vec<RawBlock>, total_rows: usize) -> OverviewRulerModel {
    if total_rows == 0 || raw.is_empty() {
        return OverviewRulerModel {
            total_rows,
            markers: Vec::new(),
        };
    }
    let total_f = total_rows as f32;
    if raw.len() <= MAX_OVERVIEW_MARKERS {
        return OverviewRulerModel {
            total_rows,
            markers: raw.into_iter().map(|b| to_marker(b, total_f)).collect(),
        };
    }
    let mut buckets: Vec<Option<RawBlock>> = (0..MAX_OVERVIEW_MARKERS).map(|_| None).collect();
    for blk in raw {
        let idx =
            ((blk.start_row * MAX_OVERVIEW_MARKERS) / total_rows).min(MAX_OVERVIEW_MARKERS - 1);
        match &mut buckets[idx] {
            Some(ex) => {
                ex.end_row = ex.end_row.max(blk.end_row);
                if blk.kind.priority() > ex.kind.priority() {
                    ex.kind = blk.kind;
                }
            }
            slot @ None => *slot = Some(blk),
        }
    }
    OverviewRulerModel {
        total_rows,
        markers: buckets
            .into_iter()
            .flatten()
            .map(|b| to_marker(b, total_f))
            .collect(),
    }
}

/// Precomputes proportional change markers once per `FileDiff` matching zero-gap split blocks 1:1.
pub fn compute_diff_overview_ruler(file_diff: Option<&FileDiff>) -> OverviewRulerModel {
    let Some(fd) = file_diff else {
        return OverviewRulerModel::default();
    };
    if fd.is_binary || fd.hunks.is_empty() {
        return OverviewRulerModel::default();
    }

    let mut raw = Vec::new();
    let mut row_cursor = 0usize;
    let mut next_change_idx = 0usize;

    for hunk in &fd.hunks {
        row_cursor += 1; // HunkHeader
        let (mut i, n) = (0, hunk.lines.len());
        while i < n {
            match hunk.lines[i].kind {
                DiffLineKind::NoNewline => i += 1,
                DiffLineKind::Context => {
                    row_cursor += 1;
                    i += 1;
                }
                DiffLineKind::Deletion | DiffLineKind::Addition => {
                    let (mut dels, mut adds) = (0usize, 0usize);
                    while i < n
                        && matches!(
                            hunk.lines[i].kind,
                            DiffLineKind::Deletion | DiffLineKind::Addition
                        )
                    {
                        if hunk.lines[i].kind == DiffLineKind::Deletion {
                            dels += 1;
                        } else {
                            adds += 1;
                        }
                        i += 1;
                    }
                    let common = dels.min(adds);
                    if common > 0 {
                        raw.push(RawBlock {
                            start_row: row_cursor,
                            end_row: row_cursor + common,
                            change_idx: next_change_idx,
                            kind: OverviewMarkerKind::Modified,
                        });
                        next_change_idx += 1;
                        row_cursor += common;
                    }
                    if adds > common {
                        let span = adds - common;
                        raw.push(RawBlock {
                            start_row: row_cursor,
                            end_row: row_cursor + span,
                            change_idx: next_change_idx,
                            kind: OverviewMarkerKind::Added,
                        });
                        next_change_idx += 1;
                        row_cursor += span;
                    }
                    if dels > common {
                        let span = dels - common;
                        raw.push(RawBlock {
                            start_row: row_cursor,
                            end_row: row_cursor + span,
                            change_idx: next_change_idx,
                            kind: OverviewMarkerKind::Removed,
                        });
                        next_change_idx += 1;
                        row_cursor += span;
                    }
                }
            }
        }
    }
    if fd.truncated {
        row_cursor += 1;
    }
    coalesce_blocks(raw, row_cursor)
}

/// Precomputes proportional conflict block markers once per `ConflictDocument`.
pub fn compute_conflict_overview_ruler(doc: &ConflictDocument) -> OverviewRulerModel {
    let mut raw = Vec::new();
    let mut row_cursor = 0usize;
    let mut ordinal = 0usize;

    for block in &doc.blocks {
        match block {
            ConflictBlock::Unchanged(lines) => row_cursor += lines.len(),
            ConflictBlock::Conflict {
                base_lines,
                ours_lines,
                theirs_lines,
                resolution,
                ..
            } => {
                let start_row = row_cursor;
                row_cursor += 1;
                let merged_len = match resolution {
                    ConflictResolution::Ours => ours_lines.len(),
                    ConflictResolution::Theirs => theirs_lines.len(),
                    ConflictResolution::BothOursFirst | ConflictResolution::BothTheirsFirst => {
                        ours_lines.len() + theirs_lines.len()
                    }
                    ConflictResolution::Base => base_lines.as_ref().map_or(0, Vec::len),
                    ConflictResolution::Custom(text) => text.lines().count(),
                    ConflictResolution::Unresolved => {
                        3 + ours_lines.len()
                            + theirs_lines.len()
                            + base_lines.as_ref().map_or(0, |b| 1 + b.len())
                    }
                };
                row_cursor += ours_lines
                    .len()
                    .max(merged_len)
                    .max(theirs_lines.len())
                    .max(1);
                let kind = if *resolution == ConflictResolution::Unresolved {
                    OverviewMarkerKind::ConflictUnresolved
                } else {
                    OverviewMarkerKind::ConflictResolved
                };
                raw.push(RawBlock {
                    start_row,
                    end_row: row_cursor,
                    change_idx: ordinal,
                    kind,
                });
                ordinal += 1;
            }
        }
    }
    coalesce_blocks(raw, row_cursor)
}
