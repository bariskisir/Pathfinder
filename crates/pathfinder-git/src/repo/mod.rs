mod blame;
mod branches;
mod clean_ignore;
mod clone;
mod commit_files;
mod commit_inspect;
mod commit_rewrite;
mod commit_squash;
mod commits;
mod config_maint;
mod conflict_ops;
mod diff_query;
mod discovery;
mod export;
mod file_ops;
mod file_ops_ext;
mod history;
mod history_query;
mod integrate;
mod remotes;
mod staging;
mod stashes;
mod tags;
pub mod types;
mod working_tree;

pub use config_maint::ConfigOriginEntry;
pub use discovery::{derive_repo_dir_name, scan_git_repositories, validate_clone_destination};
pub use types::*;

use crate::error::{GitError, GitResult};
use crate::runner::{GitCommandSpec, SystemGitRunner};
use std::fs;
use std::path::{Path, PathBuf};

/// Core Git repository handle. Domain operations are cleanly organized by
/// responsibility across sibling submodules (`working_tree`, `staging`, `commits`,
/// `branches`, `tags`, `remotes`, `integrate`, `stashes`, `history`, `blame`,
/// `config_maint`, plus extension modules like `lfs`, `subtree`, `notes`,
/// `sparse`, `rerere`, `grep`, `hooks`, `git_flow`, `submodules`, `worktrees`, `bisect`).
#[derive(Debug, Clone)]
pub struct GitRepository {
    pub(crate) root: PathBuf,
    pub(crate) git_dir: PathBuf,
    pub(crate) runner: SystemGitRunner,
}

impl GitRepository {
    pub fn open(path: impl AsRef<Path>, runner: SystemGitRunner) -> GitResult<Self> {
        let p = path.as_ref();
        if !p.exists() {
            return Err(GitError::NotARepository(p.display().to_string()));
        }
        let cwd = if p.is_file() {
            p.parent().unwrap_or(p)
        } else {
            p
        };
        let top = runner
            .run(&GitCommandSpec::new(cwd, ["rev-parse", "--show-toplevel"]).silent())
            .map_err(|_| GitError::NotARepository(p.display().to_string()))?;
        let root = PathBuf::from(top.stdout_lossy().trim());

        let gd = runner
            .run(&GitCommandSpec::new(&root, ["rev-parse", "--absolute-git-dir"]).silent())?;
        let git_dir = PathBuf::from(gd.stdout_lossy().trim());

        Ok(Self {
            root,
            git_dir,
            runner,
        })
    }

    pub fn init(
        path: impl AsRef<Path>,
        initial_branch: Option<&str>,
        runner: SystemGitRunner,
    ) -> GitResult<Self> {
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

    /// Resolves the shared Git directory (`--git-common-dir`), which equals `git_dir`
    /// in normal repositories and points to the main `.git` directory in linked worktrees.
    pub(crate) fn common_git_dir(&self) -> PathBuf {
        if let Ok(out) = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["rev-parse", "--git-common-dir"]).silent())
            && out.success
        {
            let raw = out.stdout_lossy().trim().to_string();
            if !raw.is_empty() {
                let pb = PathBuf::from(&raw);
                return if pb.is_absolute() {
                    pb
                } else {
                    self.root.join(pb)
                };
            }
        }
        self.git_dir.clone()
    }

    pub fn runner(&self) -> &SystemGitRunner {
        &self.runner
    }

    /// Returns a handle to the same repository backed by a refreshed `SystemGitRunner`.
    pub fn with_runner(&self, runner: SystemGitRunner) -> Self {
        Self {
            root: self.root.clone(),
            git_dir: self.git_dir.clone(),
            runner,
        }
    }

    pub fn repo_name(&self) -> String {
        self.root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.root.to_string_lossy().into_owned())
    }

    pub fn read_git_object(&self, spec: &str) -> Option<String> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["show", spec]).silent())
            .ok()?;
        if out.success {
            Some(out.stdout_lossy())
        } else {
            None
        }
    }
}
