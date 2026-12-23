use super::*;

pub(crate) fn build_commit_file_entries(
    app: &PathFinderApp,
    commit_hash: String,
    path: String,
    file_idx: usize,
) -> Vec<CtxEntry> {
    super::super::file_entries::build_commit_file_entries(app, commit_hash, path, file_idx)
}
