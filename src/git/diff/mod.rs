mod expand;
mod headers;
mod live;
mod parser;
mod split;
mod types;
mod word_diff;

pub use expand::{count_file_lines, expand_file_diff_gap, parse_file_lines_for_context};
pub use live::diff_texts_in_memory;
pub use parser::{parse_unified_diff, parse_unified_diff_with_limit};
pub use split::{build_untracked_file_diff, build_untracked_file_diff_limited, to_split_rows};
pub use types::{
    DiffHunk, DiffLine, DiffLineKind, DiffOptions, DiffScope, FileDiff, InlineHighlightSpan, SplitDiffRow,
};
