#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutterHoverActionKind {
    RevertToRight,
    DiscardAddedRight,
    StageToLeft,
    UnstageToRight,
    UnstageAdded,
    ConflictUseOurs,
    ConflictUseTheirs,
    ConflictClear,
    CopyAllLeftToRight,
    CopyAllRightToCenter,
    ClearEditor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoveredGutterBlock {
    pub prefix: &'static str,
    pub block_id: usize,
    pub action: GutterHoverActionKind,
    pub line_count: usize,
}
