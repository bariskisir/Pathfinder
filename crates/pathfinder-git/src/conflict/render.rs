use super::{ConflictBlock, ConflictDocument, ConflictResolution};

impl ConflictDocument {
    /// Renders the merged output using current block resolutions.
    pub fn render_merged_result(&self) -> String {
        let sep = if self.uses_crlf { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = Vec::new();

        for block in &self.blocks {
            match block {
                ConflictBlock::Unchanged(l) => lines.extend(l.iter().cloned()),
                ConflictBlock::Conflict {
                    ours_label,
                    theirs_label,
                    base_lines,
                    ours_lines,
                    theirs_lines,
                    resolution,
                    ..
                } => match resolution {
                    ConflictResolution::Ours => lines.extend(ours_lines.iter().cloned()),
                    ConflictResolution::Theirs => lines.extend(theirs_lines.iter().cloned()),
                    ConflictResolution::BothOursFirst => {
                        lines.extend(ours_lines.iter().cloned());
                        lines.extend(theirs_lines.iter().cloned());
                    }
                    ConflictResolution::BothTheirsFirst => {
                        lines.extend(theirs_lines.iter().cloned());
                        lines.extend(ours_lines.iter().cloned());
                    }
                    ConflictResolution::Base => {
                        if let Some(base) = base_lines {
                            lines.extend(base.iter().cloned());
                        }
                    }
                    ConflictResolution::Custom(text) => {
                        for l in text.lines() {
                            lines.push(l.strip_suffix('\r').unwrap_or(l).to_string());
                        }
                    }
                    ConflictResolution::Unresolved => {
                        lines.push(format!("<<<<<<< {ours_label}"));
                        lines.extend(ours_lines.iter().cloned());
                        if let Some(base) = base_lines {
                            lines.push("||||||| base".to_string());
                            lines.extend(base.iter().cloned());
                        }
                        lines.push("=======".to_string());
                        lines.extend(theirs_lines.iter().cloned());
                        lines.push(format!(">>>>>>> {theirs_label}"));
                    }
                },
            }
        }

        let mut out = lines.join(sep);
        if self.trailing_newline && !out.is_empty() {
            out.push_str(sep);
        }
        out
    }
}
