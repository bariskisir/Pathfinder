use crate::ui::views::{display_char_len, wrapped_line_height};
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_git::{ConflictBlock, ConflictDocument, ConflictResolution};

pub(super) const CS_HEADER_ROW_HEIGHT: f32 = 30.0;
const CS_PANE_WRAP_COLS: usize = 44;

pub(super) enum ConflictVirtualRow {
    ContextLine {
        ours_no: u32,
        merged_no: u32,
        theirs_no: u32,
        text: String,
        row_h: f32,
    },
    ConflictHeader {
        block_id: usize,
        ordinal: usize,
        has_base: bool,
        resolution: ConflictResolution,
    },
    ConflictLine {
        block_id: usize,
        is_block_start: bool,
        is_block_end: bool,
        ordinal: usize,
        ours: Option<(u32, String)>,
        merged: Option<(u32, String)>,
        theirs: Option<(u32, String)>,
        is_resolved: bool,
        row_h: f32,
    },
}

pub(super) struct ConflictLayout {
    pub rows: Vec<ConflictVirtualRow>,
    pub row_sizes: Vec<Size<Pixels>>,
    pub conflict_header_rows: Vec<usize>,
}

fn resolved_block_lines(
    ours_label: &str,
    theirs_label: &str,
    base_lines: Option<&Vec<String>>,
    ours_lines: &[String],
    theirs_lines: &[String],
    resolution: &ConflictResolution,
) -> Vec<String> {
    match resolution {
        ConflictResolution::Ours => ours_lines.to_vec(),
        ConflictResolution::Theirs => theirs_lines.to_vec(),
        ConflictResolution::BothOursFirst => {
            let mut out = Vec::with_capacity(ours_lines.len() + theirs_lines.len());
            out.extend(ours_lines.iter().cloned());
            out.extend(theirs_lines.iter().cloned());
            out
        }
        ConflictResolution::BothTheirsFirst => {
            let mut out = Vec::with_capacity(theirs_lines.len() + ours_lines.len());
            out.extend(theirs_lines.iter().cloned());
            out.extend(ours_lines.iter().cloned());
            out
        }
        ConflictResolution::Base => base_lines.cloned().unwrap_or_default(),
        ConflictResolution::Custom(text) => text
            .lines()
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect(),
        ConflictResolution::Unresolved => {
            let mut out = Vec::new();
            out.push(format!("<<<<<<< {ours_label}"));
            out.extend(ours_lines.iter().cloned());
            if let Some(base) = base_lines {
                out.push("||||||| base".to_string());
                out.extend(base.iter().cloned());
            }
            out.push("=======".to_string());
            out.extend(theirs_lines.iter().cloned());
            out.push(format!(">>>>>>> {theirs_label}"));
            out
        }
    }
}

/// Flattens a `ConflictDocument` into synchronized 3-pane virtual rows
/// (`Left = Ours`, `Center = Merged Result`, `Right = Theirs`) and records
/// the exact row index of each conflict block header for `Prev`/`Next Conflict` scrolling.
pub(super) fn build_conflict_layout(doc: &ConflictDocument, word_wrap: bool) -> ConflictLayout {
    let mut rows = Vec::new();
    let mut row_sizes = Vec::new();
    let mut conflict_header_rows = Vec::new();

    let mut ours_no = 1u32;
    let mut merged_no = 1u32;
    let mut theirs_no = 1u32;
    let mut ordinal = 0usize;

    for block in &doc.blocks {
        match block {
            ConflictBlock::Unchanged(lines) => {
                for line in lines {
                    let row_h =
                        wrapped_line_height(display_char_len(line), CS_PANE_WRAP_COLS, word_wrap);
                    rows.push(ConflictVirtualRow::ContextLine {
                        ours_no,
                        merged_no,
                        theirs_no,
                        text: line.clone(),
                        row_h,
                    });
                    row_sizes.push(size(px(0.0), px(row_h)));
                    ours_no += 1;
                    merged_no += 1;
                    theirs_no += 1;
                }
            }
            ConflictBlock::Conflict {
                id,
                ours_label,
                theirs_label,
                base_lines,
                ours_lines,
                theirs_lines,
                resolution,
            } => {
                let cur_ord = ordinal;
                ordinal += 1;
                conflict_header_rows.push(rows.len());

                rows.push(ConflictVirtualRow::ConflictHeader {
                    block_id: *id,
                    ordinal: cur_ord,
                    has_base: base_lines.is_some(),
                    resolution: resolution.clone(),
                });
                row_sizes.push(size(px(0.0), px(CS_HEADER_ROW_HEIGHT)));

                let merged_lines = resolved_block_lines(
                    ours_label,
                    theirs_label,
                    base_lines.as_ref(),
                    ours_lines,
                    theirs_lines,
                    resolution,
                );
                let is_resolved = *resolution != ConflictResolution::Unresolved;
                let max_rows = ours_lines
                    .len()
                    .max(merged_lines.len())
                    .max(theirs_lines.len())
                    .max(1);

                for i in 0..max_rows {
                    let take = |lines: &[String], no: &mut u32| {
                        lines.get(i).map(|s| {
                            let n = *no;
                            *no += 1;
                            (n, s.clone())
                        })
                    };
                    let (o, m, th) = (
                        take(ours_lines, &mut ours_no),
                        take(&merged_lines, &mut merged_no),
                        take(theirs_lines, &mut theirs_no),
                    );
                    let len = |v: &Option<(u32, String)>| {
                        v.as_ref().map(|(_, s)| display_char_len(s)).unwrap_or(0)
                    };
                    let row_h = wrapped_line_height(
                        len(&o).max(len(&m)).max(len(&th)),
                        CS_PANE_WRAP_COLS,
                        word_wrap,
                    );
                    rows.push(ConflictVirtualRow::ConflictLine {
                        block_id: *id,
                        is_block_start: i == 0,
                        is_block_end: i + 1 == max_rows,
                        ordinal: cur_ord,
                        ours: o,
                        merged: m,
                        theirs: th,
                        is_resolved,
                        row_h,
                    });
                    row_sizes.push(size(px(0.0), px(row_h)));
                }
            }
        }
    }

    ConflictLayout {
        rows,
        row_sizes,
        conflict_header_rows,
    }
}

pub(crate) fn conflict_header_row_indices(doc: &ConflictDocument, word_wrap: bool) -> Vec<usize> {
    build_conflict_layout(doc, word_wrap).conflict_header_rows
}
