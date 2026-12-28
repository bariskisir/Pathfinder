#![deny(clippy::print_stdout, clippy::print_stderr)]

#[path = "history/bisect.rs"]
pub mod bisect;
pub mod conflict;
pub mod diff;
pub mod error;
#[path = "operations/git_flow.rs"]
pub mod git_flow;
pub mod graph;
#[path = "history/grep.rs"]
pub mod grep;
#[path = "operations/hooks.rs"]
pub mod hooks;
pub mod hosting;
pub mod interactive_rebase;
#[path = "history/investigate.rs"]
pub mod investigate;
#[path = "operations/lfs.rs"]
pub mod lfs;
#[path = "history/notes.rs"]
pub mod notes;
pub mod patch;
#[path = "operations/pull_request.rs"]
pub mod pull_request;
pub mod repo;
#[path = "operations/rerere.rs"]
pub mod rerere;
pub mod runner;
#[path = "operations/sparse.rs"]
pub mod sparse;
pub mod ssh_host;
pub mod status;
#[path = "operations/submodules.rs"]
pub mod submodules;
#[path = "operations/subtree.rs"]
pub mod subtree;
pub mod watcher;
#[path = "operations/worktrees.rs"]
pub mod worktrees;

pub use bisect::BisectStepOutput;
pub use conflict::{ConflictBlock, ConflictDocument, ConflictResolution};
pub use diff::{
    DiffHunk, DiffLine, DiffLineKind, DiffOptions, DiffScope, FileDiff, InlineHighlightSpan, SplitDiffRow,
    build_untracked_file_diff, build_untracked_file_diff_limited, count_file_lines, diff_texts_in_memory,
    expand_file_diff_gap, parse_file_lines_for_context, parse_unified_diff, parse_unified_diff_with_limit,
    to_split_rows,
};
pub use error::Error;
pub use error::GitError;
pub use error::GitResult;
pub use error::Result;
pub use git_flow::{GitFlowConfig, GitFlowMode};
pub use graph::{CommitEntry, GraphEdge, GraphRow, RefDecoration, RefKind, compute_commit_graph};
pub use grep::GrepMatch;
pub use hooks::GitHookInfo;
pub use hosting::{
    HostingProvider, ParsedRemoteUrl, extract_clone_url_from_text, parse_remote_url, read_primary_remote_url,
    resolve_clone_source,
};
pub use interactive_rebase::{RebaseAction, RebaseTodoItem, format_rebase_todo};
pub use investigate::{InvestigateEntry, InvestigateMode, InvestigateQuery, InvestigateResult};
pub use lfs::{LfsLockInfo, LfsStatusInfo};
pub use notes::GitNoteEntry;
pub use patch::{PartialPatchAction, build_hunk_patch, build_lines_patch};
pub use repo::ConfigOriginEntry;
pub use repo::{
    BlameLine, BranchInfo, CleanScope, CloneDestStatus, CloneOptions, CommitFileChange, CommitOptions,
    CommitSignatureInfo, ConfigEntry, FetchOptions, GitRepository, LogQuery, MergeMode, PullMode, PullOptions,
    PushOptions, RebaseOptions, ReflogEntry, RemoteInfo, ResetMode, StashEntry, StashSaveOptions, TagInfo,
    derive_repo_dir_name, scan_git_repositories, validate_clone_destination,
};
pub use rerere::RerereStatus;
pub use runner::{
    CommandRunner, GitCommandOutput, GitCommandSpec, GitInstallationStatus, GitOutputEntry, OutputLog,
    SystemGitRunner,
};
pub use sparse::SparseCheckoutInfo;
pub use ssh_host::{
    SshHostKeyStatus, SshHostVerificationPrompt, SshLookupTarget, accept_ssh_host_key,
    is_ssh_host_key_changed_stderr, is_ssh_host_key_error, is_ssh_host_key_stderr, probe_ssh_host_verification,
    ssh_host_key_error_stderr,
};
pub use status::{
    BranchHeadInfo, DirectoryNode, FileChangeKind, FileStatusEntry, RepoOperationState, RepoStatusSnapshot,
    SubmoduleDirtyInfo, build_directory_tree, detect_operation_state, filter_files, parse_porcelain_v2_z,
};
pub use submodules::{SubmoduleChangeEntry, SubmoduleInfo, SubmoduleStatusKind};
pub use subtree::SubtreeEntry;
pub use watcher::{RepoWatcher, WatchSignal, is_relevant_repo_path};
pub use worktrees::{WorktreeInfo, WorktreeStatusSummary};
