use crate::git::error::GitResult;
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use crate::git::status::{
    DirectoryNode, FileChangeKind, FileStatusEntry, RepoStatusSnapshot, build_directory_tree,
    detect_operation_state, parse_porcelain_v2_z,
};
use std::collections::HashSet;

const MAX_METADATA_STAT_ENTRIES: usize = 500;

impl GitRepository {
    pub fn status(&self, include_unchanged: bool) -> GitResult<RepoStatusSnapshot> {
        self.status_with_options(include_unchanged, true)
    }

    pub fn status_with_options(
        &self,
        include_unchanged: bool,
        include_ignored: bool,
    ) -> GitResult<RepoStatusSnapshot> {
        self.status_with_filters(include_unchanged, include_ignored, false, false)
    }

    pub fn status_with_filters(
        &self,
        include_unchanged: bool,
        include_ignored: bool,
        include_assume_unchanged: bool,
        include_skipped: bool,
    ) -> GitResult<RepoStatusSnapshot> {
        let ignored_flag = if include_ignored { "--ignored=matching" } else { "--ignored=no" };
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "status",
                    "--porcelain=v2",
                    "--branch",
                    "--untracked-files=all",
                    ignored_flag,
                    "-z",
                ],
            )
            .silent(),
        )?;
        let (branch, mut entries) = parse_porcelain_v2_z(&out.stdout);

        if include_assume_unchanged {
            let existing: HashSet<String> = entries.iter().map(|e| e.path.clone()).collect();
            for path in self.list_assume_unchanged().unwrap_or_default() {
                if !existing.contains(&path) {
                    entries.push(synthetic_entry(path, FileChangeKind::AssumeUnchanged));
                }
            }
        }
        if include_skipped {
            let existing: HashSet<String> = entries.iter().map(|e| e.path.clone()).collect();
            for path in self.list_skip_worktree().unwrap_or_default() {
                if !existing.contains(&path) {
                    entries.push(synthetic_entry(path, FileChangeKind::SkipWorktree));
                }
            }
        }

        if include_unchanged {
            let existing: HashSet<String> = entries.iter().map(|e| e.path.clone()).collect();
            for tracked in self.list_tracked_files()? {
                if !existing.contains(&tracked) {
                    entries.push(synthetic_entry(tracked, FileChangeKind::Unmodified));
                }
            }
        }

        if entries.len() <= MAX_METADATA_STAT_ENTRIES {
            for entry in &mut entries {
                entry.populate_fs_metadata(&self.root);
            }
        }

        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let operation = detect_operation_state(&self.git_dir);

        Ok(RepoStatusSnapshot { repo_root: self.root.clone(), branch, operation, entries })
    }

    pub fn list_tracked_files(&self) -> GitResult<Vec<String>> {
        let out = self.runner.run(&GitCommandSpec::new(&self.root, ["ls-files", "-z"]).silent())?;
        Ok(out
            .stdout
            .split(|&b| b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect())
    }

    pub fn directory_tree_fast(&self, snapshot: &RepoStatusSnapshot) -> DirectoryNode {
        build_directory_tree(&self.repo_name(), &snapshot.entries, &[])
    }

    pub fn directory_tree(&self, snapshot: &RepoStatusSnapshot) -> GitResult<DirectoryNode> {
        let tracked = self.list_tracked_files().unwrap_or_default();
        Ok(build_directory_tree(&self.repo_name(), &snapshot.entries, &tracked))
    }
}

fn synthetic_entry(path: String, worktree: FileChangeKind) -> FileStatusEntry {
    FileStatusEntry {
        path,
        orig_path: None,
        index: FileChangeKind::Unmodified,
        worktree,
        is_conflict: false,
        conflict_code: None,
        is_submodule: false,
        submodule: None,
        size_bytes: None,
        modified_unix: None,
    }
}
