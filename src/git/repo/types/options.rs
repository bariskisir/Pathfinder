#[derive(Debug, Clone, Default)]
pub struct CommitOptions {
    pub message: String,
    pub amend: bool,
    pub signoff: bool,
    pub no_verify: bool,
    pub gpg_sign: bool,
    pub allow_empty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullMode {
    Merge,
    Rebase,
    FastForwardOnly,
}

#[derive(Debug, Clone, Default)]
pub struct PullOptions {
    pub remote: Option<String>,
    pub branch: Option<String>,
    pub mode: Option<PullMode>,
    pub autostash: bool,
    pub prune: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PushOptions {
    pub remote: Option<String>,
    pub refspec: Option<String>,
    pub set_upstream: bool,
    pub force_with_lease: bool,
    pub force: bool,
    pub push_tags: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FetchOptions {
    pub remote: Option<String>,
    pub all: bool,
    pub prune: bool,
    pub tags: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeMode {
    Default,
    FastForwardOnly,
    NoFastForward,
    Squash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetMode {
    Soft,
    Mixed,
    Hard,
    Keep,
    Merge,
}

#[derive(Debug, Clone, Default)]
pub struct RebaseOptions {
    pub onto: String,
    pub upstream: Option<String>,
    pub autostash: bool,
    pub rebase_merges: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StashSaveOptions {
    pub message: Option<String>,
    pub include_untracked: bool,
    pub keep_index: bool,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneOptions {
    pub branch: Option<String>,
    pub depth: Option<u32>,
    pub recursive_submodules: bool,
    pub fetch_all_heads_and_tags: bool,
    pub partial_blob_limit: Option<String>,
}

impl Default for CloneOptions {
    fn default() -> Self {
        Self {
            branch: None,
            depth: None,
            recursive_submodules: true,
            fetch_all_heads_and_tags: true,
            partial_blob_limit: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneDestStatus {
    Ready,
    ExistingGitRepo,
    NonEmptyDir,
    InvalidPath,
}

#[derive(Debug, Clone, Default)]
pub struct LogQuery {
    pub max_count: usize,
    pub skip: usize,
    pub all_refs: bool,
    pub first_parent: bool,
    pub date_order: bool,
    pub branch_or_ref: Option<String>,

    pub extra_refs: Vec<String>,
    pub path_filter: Option<String>,
    pub follow_renames: bool,
    pub search_message: Option<String>,
    pub search_author: Option<String>,
    pub pickaxe_content: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanScope {
    Untracked,
    Ignored,
    Both,
}
