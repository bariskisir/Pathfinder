#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SplitBlockKind {
    Modified,
    PureAddition,
    PureDeletion,
}

#[derive(Debug, Clone)]
pub(crate) struct SplitBlockAction {
    pub block_id: usize,
    pub hunk_idx: usize,
    pub line_indices: Vec<usize>,
    pub kind: SplitBlockKind,
    pub is_untracked_file: bool,
    pub file_path: String,
    pub line_count: usize,
}
