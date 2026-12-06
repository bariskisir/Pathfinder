mod layout;
mod refs;

pub use layout::compute_commit_graph;
pub use refs::parse_ref_decorations;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefKind {
    Head,
    LocalBranch,
    RemoteBranch,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefDecoration {
    pub name: String,
    pub kind: RefKind,
    pub is_current: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitEntry {
    pub hash: String,
    pub short_hash: String,
    pub parents: Vec<String>,
    pub author_name: String,
    pub author_email: String,
    pub author_timestamp: i64,
    pub subject: String,
    pub body: String,
    pub refs: Vec<RefDecoration>,
    /// True when this commit is not yet reachable from any remote tracking ref (`refs/remotes/*`).
    #[serde(default)]
    pub unpushed: bool,
}

impl CommitEntry {
    pub fn is_merge(&self) -> bool {
        self.parents.len() > 1
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from_col: usize,
    pub to_col: usize,
    pub color_idx: usize,
    pub is_merge_parent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphRow {
    pub commit: CommitEntry,
    pub column: usize,
    pub color_idx: usize,
    pub max_lanes: usize,
    /// Lanes continuing straight through this row: `(column, color_idx)`.
    pub passing_lanes: Vec<(usize, usize)>,
    /// Edges connecting this commit downwards to its parent lanes.
    pub edges_to_parents: Vec<GraphEdge>,
    /// Incoming lanes from above that collapse into `column` (multiple branches pointing here).
    pub collapsing_lanes: Vec<(usize, usize)>,
}
