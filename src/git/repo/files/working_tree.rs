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
                    if self.detect_renames { "--renames" } else { "--no-renames" },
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

        if self.detect_untracked && entries.iter().any(|e| e.worktree == FileChangeKind::Deleted) {
            self.match_untracked_renames(&mut entries);
        }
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

impl GitRepository {
    fn match_untracked_renames(&self, entries: &mut [FileStatusEntry]) {
        let paths: Vec<_> = entries.iter().filter(|e| e.is_untracked()).map(|e| e.path.as_str()).collect();
        if paths.is_empty() {
            return;
        }
        let Ok(temp) = tempfile::Builder::new().prefix("detect-").tempdir_in(&self.git_dir) else {
            return;
        };
        let index = temp.path().join("index");
        if std::fs::copy(self.git_dir.join("index"), &index).is_err() {
            return;
        }
        let run = |cmd: GitCommandSpec| {
            self.runner.run(&cmd.with_env("GIT_INDEX_FILE", index.to_string_lossy().as_ref()).silent())
        };
        let mut input = paths.join("\0").into_bytes();
        input.push(0);
        if run(GitCommandSpec::new(&self.root, ["add", "-N", "--pathspec-from-file=-", "--pathspec-file-nul"])
            .literal_paths()
            .with_stdin(input))
        .is_err()
        {
            return;
        }
        let Ok(out) =
            run(GitCommandSpec::new(&self.root, ["status", "--porcelain=v2", "--renames", "-z", "-uno"]))
        else {
            return;
        };
        let sources: std::collections::HashMap<_, _> = parse_porcelain_v2_z(&out.stdout)
            .1
            .into_iter()
            .filter(|e| e.worktree == FileChangeKind::Renamed)
            .filter_map(|e| Some((e.path, e.orig_path?)))
            .collect();
        for e in entries.iter_mut().filter(|e| e.is_untracked()) {
            e.orig_path = sources.get(&e.path).cloned();
        }
    }

    pub(crate) fn inconsistent_submodules(&self) -> bool {
        let file = self.root.join(".gitmodules");
        if !file.is_file() {
            return false;
        }
        let Ok(cfg) = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                ["config", "-z", "--file", ".gitmodules", "--get-regexp", "^submodule\\..*\\.path$"],
            )
            .silent(),
        ) else {
            return false;
        };
        if !cfg.success && !cfg.stderr_lossy().is_empty() {
            return true;
        }
        let raw = cfg.stdout_lossy();
        let declared: HashSet<_> = raw.split('\0').filter_map(|e| e.split_once('\n').map(|(_, v)| v)).collect();
        let Ok(index) = self.runner.run(&GitCommandSpec::new(&self.root, ["ls-files", "--stage", "-z"]).silent())
        else {
            return false;
        };
        let raw = index.stdout_lossy();
        let tracked: HashSet<_> = raw
            .split('\0')
            .filter(|e| e.starts_with("160000 "))
            .filter_map(|e| e.split_once('\t').map(|(_, v)| v))
            .collect();
        tracked != declared
    }
}
