use super::*;

pub(super) fn mark_changes(rows: &mut [IeRow]) -> Vec<IeNavChange> {
    let mut changes = Vec::new();
    let mut row_idx = 0usize;
    while row_idx < rows.len() {
        if rows[row_idx].left_block.is_none() && rows[row_idx].right_block.is_none() {
            row_idx += 1;
            continue;
        }
        let start = row_idx;
        let mut lb = rows[row_idx].left_block;
        let mut rb = rows[row_idx].right_block;
        let mut idx_lno = rows[row_idx].index.as_ref().map(|c| c.line_no as usize);
        let mut has_mod = false;
        let mut has_add = false;
        let mut has_rem = false;
        while row_idx < rows.len() && (rows[row_idx].left_block.is_some() || rows[row_idx].right_block.is_some()) {
            let r = &rows[row_idx];
            lb = lb.or(r.left_block);
            rb = rb.or(r.right_block);
            idx_lno = idx_lno.or_else(|| r.index.as_ref().map(|c| c.line_no as usize));
            for c in [r.head.as_ref(), r.index.as_ref(), r.worktree.as_ref()].into_iter().flatten() {
                match c.kind {
                    IeChangeKind::Modified => has_mod = true,
                    IeChangeKind::Added => has_add = true,
                    IeChangeKind::Removed => has_rem = true,
                    IeChangeKind::Context => {}
                }
            }
            row_idx += 1;
        }
        let cid = changes.len();
        for row in &mut rows[start..row_idx] {
            row.change_id = Some(cid);
        }
        let marker_kind = if has_mod || (has_add && has_rem) {
            OverviewMarkerKind::Modified
        } else if has_add {
            OverviewMarkerKind::Added
        } else {
            OverviewMarkerKind::Removed
        };
        changes.push(IeNavChange {
            first_row: start,
            row_count: row_idx - start,
            index_line_1based: idx_lno.unwrap_or(1).max(1),
            left_block: lb,
            right_block: rb,
            kind: marker_kind,
        });
    }

    changes
}

pub(crate) fn compute_index_editor_ruler(doc: &IndexEditorDoc) -> OverviewRulerModel {
    let total = doc.rows.len();
    if total == 0 || doc.changes.is_empty() {
        return OverviewRulerModel::default();
    }
    let total_f = total as f32;
    let markers = doc
        .changes
        .iter()
        .enumerate()
        .map(|(change_idx, ch)| OverviewMarker {
            start_frac: (ch.first_row as f32 / total_f).clamp(0.0, 0.985),
            span_frac: ((ch.row_count as f32) / total_f).max(0.008),
            target_row: ch.first_row,
            change_idx,
            kind: ch.kind,
        })
        .collect();
    OverviewRulerModel { total_rows: total, markers }
}
