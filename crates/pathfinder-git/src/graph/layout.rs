use super::{CommitEntry, GraphEdge, GraphRow};

/// Computes a deterministic, non-overlapping multi-lane commit graph layout from
/// topologically ordered commits (`git log --topo-order`).
pub fn compute_commit_graph(commits: Vec<CommitEntry>) -> Vec<GraphRow> {
    // Each active lane tracks `(expected_commit_hash, color_idx)`.
    let mut lanes: Vec<Option<(String, usize)>> = Vec::new();
    let mut next_color: usize = 0;
    let mut rows = Vec::with_capacity(commits.len());

    let mut alloc_color = || {
        let c = next_color % 16;
        next_color = next_color.wrapping_add(1);
        c
    };

    for commit in commits {
        // Find all lanes expecting this commit hash.
        let matching_cols: Vec<usize> = lanes
            .iter()
            .enumerate()
            .filter_map(|(col, slot)| {
                slot.as_ref()
                    .and_then(|(h, _)| (h == &commit.hash).then_some(col))
            })
            .collect();

        let (column, color_idx, collapsing_lanes) = if let Some(&primary) = matching_cols.first()
            && let Some((_, color)) = lanes[primary].as_ref()
        {
            let color = *color;
            let mut collapsing = Vec::new();
            for &extra_col in &matching_cols[1..] {
                if let Some((_, c)) = lanes[extra_col].take() {
                    collapsing.push((extra_col, c));
                }
            }
            (primary, color, collapsing)
        } else {
            // New head tip: reuse first empty lane or append.
            let color = alloc_color();
            if let Some(empty_col) = lanes.iter().position(Option::is_none) {
                lanes[empty_col] = Some((commit.hash.clone(), color));
                (empty_col, color, Vec::new())
            } else {
                let col = lanes.len();
                lanes.push(Some((commit.hash.clone(), color)));
                (col, color, Vec::new())
            }
        };

        // Record lanes passing untouched through this row.
        let passing_lanes: Vec<(usize, usize)> = lanes
            .iter()
            .enumerate()
            .filter_map(|(col, slot)| {
                if col == column {
                    return None;
                }
                slot.as_ref().map(|(_, c)| (col, *c))
            })
            .collect();

        // Advance `column` to first parent, and route merge parents to existing or new lanes.
        let mut edges_to_parents = Vec::new();
        if commit.parents.is_empty() {
            lanes[column] = None;
        } else {
            let first_parent = &commit.parents[0];
            // Check if a LEFTWARD lane already expects `first_parent` (collapse right into left);
            // if a rightward lane expects it, keep `column` so main trunk stays leftmost and collapses cleanly on parent row.
            if let Some(existing_col) = lanes.iter().enumerate().find_map(|(col, slot)| {
                if col >= column {
                    return None;
                }
                slot.as_ref()
                    .and_then(|(h, _)| (h == first_parent).then_some(col))
            }) {
                lanes[column] = None;
                edges_to_parents.push(GraphEdge {
                    from_col: column,
                    to_col: existing_col,
                    color_idx,
                    is_merge_parent: false,
                });
            } else {
                lanes[column] = Some((first_parent.clone(), color_idx));
                edges_to_parents.push(GraphEdge {
                    from_col: column,
                    to_col: column,
                    color_idx,
                    is_merge_parent: false,
                });
            }

            // Secondary (merge) parents
            for merge_parent in &commit.parents[1..] {
                if let Some((existing_col, existing_color)) =
                    lanes.iter().enumerate().find_map(|(col, slot)| {
                        slot.as_ref()
                            .and_then(|(h, c)| (h == merge_parent).then_some((col, *c)))
                    })
                {
                    edges_to_parents.push(GraphEdge {
                        from_col: column,
                        to_col: existing_col,
                        color_idx: existing_color,
                        is_merge_parent: true,
                    });
                } else {
                    let parent_color = alloc_color();
                    let target_col = if let Some(empty_col) = lanes.iter().position(Option::is_none)
                    {
                        lanes[empty_col] = Some((merge_parent.clone(), parent_color));
                        empty_col
                    } else {
                        let col = lanes.len();
                        lanes.push(Some((merge_parent.clone(), parent_color)));
                        col
                    };
                    edges_to_parents.push(GraphEdge {
                        from_col: column,
                        to_col: target_col,
                        color_idx: parent_color,
                        is_merge_parent: true,
                    });
                }
            }
        }

        // Trim trailing empty slots so graph stays compact.
        while matches!(lanes.last(), Some(None)) {
            lanes.pop();
        }

        let max_lanes = lanes
            .len()
            .max(column + 1)
            .max(
                edges_to_parents
                    .iter()
                    .map(|e| e.to_col + 1)
                    .max()
                    .unwrap_or(0),
            )
            .max(passing_lanes.iter().map(|(c, _)| c + 1).max().unwrap_or(0));

        rows.push(GraphRow {
            commit,
            column,
            color_idx,
            max_lanes,
            passing_lanes,
            edges_to_parents,
            collapsing_lanes,
        });
    }

    rows
}
