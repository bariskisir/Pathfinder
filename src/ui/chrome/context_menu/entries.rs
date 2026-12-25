use super::{
    CtxEntry, commit_entries, dir_entries, file_entries, local_branch, remote_branch, repo_entries, repo_extra,
    saved_file_filters, section_and_commit_file, stash_blame, tag_entries, worktree_entries,
};
use crate::state::{ContextMenuTarget, PathFinderApp};

pub(in crate::ui::chrome) fn build_context_entries(
    app: &PathFinderApp,
    target: ContextMenuTarget,
) -> Vec<CtxEntry> {
    match target {
        ContextMenuTarget::Repository { path, name, is_open, favorite } => {
            repo_entries::build_repo_entries(app, path, name, is_open, favorite)
        }
        ContextMenuTarget::Worktree { path, name, branch, is_locked } => {
            worktree_entries::build_worktree_entries(app, path, name, branch, is_locked)
        }
        ContextMenuTarget::WorktreeFolder { key, label, expanded, descendants } => {
            worktree_entries::build_worktree_folder_entries(app, key, label, expanded, descendants)
        }
        ContextMenuTarget::RepoGroup { name, expanded } => {
            repo_extra::build_repo_group_entries(app, name, expanded)
        }
        ContextMenuTarget::Directory { rel_path, name } => {
            dir_entries::build_directory_entries(app, rel_path, name)
        }
        ContextMenuTarget::LocalBranch { name, is_current } => {
            local_branch::build_local_branch_entries(app, name, is_current)
        }
        ContextMenuTarget::BranchSection { kind, url } => {
            section_and_commit_file::build_branch_section_entries(app, kind, url)
        }
        ContextMenuTarget::RemoteBranch { name } => remote_branch::build_remote_branch_entries(app, name),
        ContextMenuTarget::Tag { name } => tag_entries::build_tag_entries(app, name),
        ContextMenuTarget::File { path, is_staged, is_unstaged, is_untracked, is_conflict } => {
            file_entries::build_file_entries(app, path, is_staged, is_unstaged, is_untracked, is_conflict)
        }
        ContextMenuTarget::SavedFileFilters { current } => saved_file_filters::build_entries(app, current),
        ContextMenuTarget::CommitFile { commit_hash, path, file_idx } => {
            section_and_commit_file::build_commit_file_entries(app, commit_hash, path, file_idx)
        }
        ContextMenuTarget::Commit { hash, short_hash, subject } => {
            commit_entries::build_commit_entries(app, hash, short_hash, subject)
        }
        ContextMenuTarget::Stash { selector, message } => stash_blame::build_stash_entries(app, selector, message),
        ContextMenuTarget::BlameLine { path, commit_hash, short_hash, summary, previous_commit } => {
            stash_blame::build_blame_line_entries(app, path, commit_hash, short_hash, summary, previous_commit)
        }
    }
}
