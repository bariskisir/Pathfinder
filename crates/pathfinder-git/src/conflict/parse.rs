use super::{ConflictBlock, ConflictDocument, ConflictResolution};

impl ConflictDocument {
    /// Parses a conflicted working-tree file containing standard Git (`<<<<<<<` / `=======` / `>>>>>>>`)
    /// or diff3 (`<<<<<<<` / `|||||||` / `=======` / `>>>>>>>`) conflict markers.
    pub fn from_working_tree(
        path: impl Into<String>,
        working_tree_text: &str,
        base_text: Option<String>,
        ours_text: Option<String>,
        theirs_text: Option<String>,
    ) -> Self {
        let uses_crlf = working_tree_text.contains("\r\n");
        let trailing_newline = working_tree_text.ends_with('\n');
        let raw_lines: Vec<String> = working_tree_text
            .lines()
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect();

        let mut blocks = Vec::new();
        let mut unchanged_buf: Vec<String> = Vec::new();
        let mut i = 0;
        let mut next_id = 0usize;

        while i < raw_lines.len() {
            if let Some(ours_lbl) = raw_lines[i].strip_prefix("<<<<<<<") {
                if !unchanged_buf.is_empty() {
                    blocks.push(ConflictBlock::Unchanged(std::mem::take(&mut unchanged_buf)));
                }
                let ours_label = ours_lbl.trim().to_string();
                i += 1;

                let mut ours_lines = Vec::new();
                let mut base_lines: Option<Vec<String>> = None;
                let mut theirs_lines = Vec::new();
                let mut theirs_label = String::new();
                let mut section = 0u8; // 0 = ours, 1 = base, 2 = theirs

                while i < raw_lines.len() {
                    let line = &raw_lines[i];
                    if line.starts_with("|||||||") && section == 0 {
                        base_lines = Some(Vec::new());
                        section = 1;
                    } else if section <= 1 && line.len() >= 7 && line.bytes().all(|b| b == b'=') {
                        section = 2;
                    } else if let Some(lbl) = line.strip_prefix(">>>>>>>") {
                        theirs_label = lbl.trim().to_string();
                        i += 1;
                        break;
                    } else {
                        match section {
                            0 => ours_lines.push(line.clone()),
                            1 => {
                                if let Some(b) = base_lines.as_mut() {
                                    b.push(line.clone());
                                }
                            }
                            _ => theirs_lines.push(line.clone()),
                        }
                    }
                    i += 1;
                }

                blocks.push(ConflictBlock::Conflict {
                    id: next_id,
                    ours_label,
                    theirs_label,
                    base_lines,
                    ours_lines,
                    theirs_lines,
                    resolution: ConflictResolution::Unresolved,
                });
                next_id += 1;
            } else {
                unchanged_buf.push(raw_lines[i].clone());
                i += 1;
            }
        }

        if !unchanged_buf.is_empty() {
            blocks.push(ConflictBlock::Unchanged(unchanged_buf));
        }

        Self {
            path: path.into(),
            base_text,
            ours_text,
            theirs_text,
            blocks,
            uses_crlf,
            trailing_newline,
        }
    }
}
