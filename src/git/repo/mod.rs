#[path = "history/blame.rs"]
mod blame;
mod branches;
#[path = "files/clean.rs"]
mod clean;
#[path = "files/clean_ignore.rs"]
mod clean_ignore;
mod clone;
#[path = "history/commit_files.rs"]
mod commit_files;
#[path = "history/commit_inspect.rs"]
mod commit_inspect;
#[path = "history/commit_rewrite.rs"]
mod commit_rewrite;
#[path = "history/commit_selection.rs"]
mod commit_selection;
#[path = "history/commit_squash.rs"]
mod commit_squash;
#[path = "history/commits.rs"]
mod commits;
mod config_maint;
#[path = "files/conflict_ops.rs"]
mod conflict_ops;
#[path = "files/diff_query.rs"]
mod diff_query;
mod discovery;
mod export;
#[path = "files/file_ops.rs"]
mod file_ops;
#[path = "files/file_ops_ext.rs"]
mod file_ops_ext;
#[path = "history/history.rs"]
mod history;
#[path = "history/history_query.rs"]
mod history_query;
mod integrate;
mod remotes;
#[path = "files/staging.rs"]
mod staging;
mod stashes;
mod tags;
pub mod types;
#[path = "files/working_tree.rs"]
mod working_tree;

pub use config_maint::ConfigOriginEntry;
pub use discovery::{derive_repo_dir_name, scan_git_repositories, validate_clone_destination};
pub use types::*;

use crate::git::error::{GitError, GitResult};
use crate::git::runner::{GitCommandSpec, SystemGitRunner};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct GitRepository {
    pub(crate) root: PathBuf,
    pub(crate) git_dir: PathBuf,
    pub(crate) runner: SystemGitRunner,
    detect_renames: bool,
    detect_untracked: bool,
}

impl GitRepository {
    pub fn open(path: impl AsRef<Path>, runner: SystemGitRunner) -> GitResult<Self> {
        let p = path.as_ref();
        if !p.exists() {
            return Err(GitError::NotARepository(p.display().to_string()));
        }
        let cwd = if p.is_file() { p.parent().unwrap_or(p) } else { p };
        let top = runner
            .run(&GitCommandSpec::new(cwd, ["rev-parse", "--show-toplevel"]).silent())
            .map_err(|_| GitError::NotARepository(p.display().to_string()))?;
        let root = PathBuf::from(top.stdout_lossy().trim());

        let gd = runner.run(&GitCommandSpec::new(&root, ["rev-parse", "--absolute-git-dir"]).silent())?;
        let git_dir = PathBuf::from(gd.stdout_lossy().trim());

        Ok(Self { root, git_dir, runner, detect_renames: true, detect_untracked: false })
    }

    pub fn init(path: impl AsRef<Path>, initial_branch: Option<&str>, runner: SystemGitRunner) -> GitResult<Self> {
        let p = path.as_ref();
        fs::create_dir_all(p)?;
        let mut args = vec!["init".to_string()];
        if let Some(branch) = initial_branch
            && !branch.trim().is_empty()
        {
            args.push("-b".to_string());
            args.push(branch.trim().to_string());
        }
        runner.run(&GitCommandSpec::new(p, args))?;
        Self::open(p, runner)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn git_dir(&self) -> &Path {
        &self.git_dir
    }

    pub(crate) fn common_git_dir(&self) -> PathBuf {
        if let Ok(out) =
            self.runner.run_raw(&GitCommandSpec::new(&self.root, ["rev-parse", "--git-common-dir"]).silent())
            && out.success
        {
            let raw = out.stdout_lossy().trim().to_string();
            if !raw.is_empty() {
                let pb = PathBuf::from(&raw);
                return if pb.is_absolute() { pb } else { self.root.join(pb) };
            }
        }
        self.git_dir.clone()
    }

    pub fn runner(&self) -> &SystemGitRunner {
        &self.runner
    }

    pub fn with_runner(&self, runner: SystemGitRunner) -> Self {
        Self { runner, ..self.clone() }
    }

    pub(crate) fn with_rename_detection(mut self, enabled: bool, untracked: bool) -> Self {
        self.detect_renames = enabled;
        self.detect_untracked = enabled && untracked;
        self
    }

    pub fn repo_name(&self) -> String {
        self.root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.root.to_string_lossy().into_owned())
    }

    pub fn read_git_object(&self, spec: &str) -> Option<String> {
        let out = self.runner.run_raw(&GitCommandSpec::new(&self.root, ["show", spec]).silent()).ok()?;
        if out.success { Some(out.stdout_lossy()) } else { None }
    }
}
