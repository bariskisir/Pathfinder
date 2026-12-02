mod parse;
mod render;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolution {
    Unresolved,
    Ours,
    Theirs,
    BothOursFirst,
    BothTheirsFirst,
    Base,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictBlock {
    Unchanged(Vec<String>),
    Conflict {
        id: usize,
        ours_label: String,
        theirs_label: String,
        base_lines: Option<Vec<String>>,
        ours_lines: Vec<String>,
        theirs_lines: Vec<String>,
        resolution: ConflictResolution,
    },
}

/// Complete 3-way conflict document backing the Conflict Solver view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictDocument {
    pub path: String,
    pub base_text: Option<String>,
    pub ours_text: Option<String>,
    pub theirs_text: Option<String>,
    pub blocks: Vec<ConflictBlock>,
    pub uses_crlf: bool,
    pub trailing_newline: bool,
}

impl ConflictDocument {
    pub fn total_conflicts(&self) -> usize {
        self.blocks
            .iter()
            .filter(|b| matches!(b, ConflictBlock::Conflict { .. }))
            .count()
    }

    pub fn unresolved_count(&self) -> usize {
        self.blocks
            .iter()
            .filter(|b| {
                matches!(
                    b,
                    ConflictBlock::Conflict {
                        resolution: ConflictResolution::Unresolved,
                        ..
                    }
                )
            })
            .count()
    }

    pub fn is_fully_resolved(&self) -> bool {
        self.unresolved_count() == 0
    }

    pub fn resolve_block(&mut self, block_id: usize, resolution: ConflictResolution) -> bool {
        for block in &mut self.blocks {
            if let ConflictBlock::Conflict {
                id,
                resolution: slot,
                ..
            } = block
                && *id == block_id
            {
                *slot = resolution;
                return true;
            }
        }
        false
    }

    pub fn resolve_all(&mut self, resolution: ConflictResolution) {
        for block in &mut self.blocks {
            if let ConflictBlock::Conflict {
                resolution: slot, ..
            } = block
            {
                *slot = resolution.clone();
            }
        }
    }
}
