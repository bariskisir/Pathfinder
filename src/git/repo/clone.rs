use crate::git::error::{GitError, GitResult};
use crate::git::repo::{CloneOptions, GitRepository};
use crate::git::runner::{GitCommandSpec, SystemGitRunner};
use std::fs;
use std::path::Path;

impl GitRepository {
    pub fn clone_repo(
        url: &str,
        target_dir: impl AsRef<Path>,
        opts: &CloneOptions,
        runner: SystemGitRunner,
    ) -> GitResult<Self> {
        let target = target_dir.as_ref();
        let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let mut args = vec!["clone".to_string()];
        if let Some(b) = &opts.branch
            && !b.trim().is_empty()
        {
            args.push("--branch".to_string());
            args.push(b.trim().to_string());
        }
        if !opts.fetch_all_heads_and_tags {
            args.push("--single-branch".to_string());
            args.push("--no-tags".to_string());
        }
        if let Some(depth) = opts.depth
            && depth > 0
        {
            args.push("--no-local".to_string());
            args.push("--depth".to_string());
            args.push(depth.to_string());
        }
        if let Some(limit) = &opts.partial_blob_limit
            && !limit.trim().is_empty()
        {
            if !args.iter().any(|a| a == "--no-local") {
                args.push("--no-local".to_string());
            }
            args.push(format!("--filter=blob:limit={}", limit.trim()));
        }
        if opts.recursive_submodules {
            args.push("--recurse-submodules".to_string());
        }
        args.push("--".to_string());
        args.push(url.to_string());
        args.push(target.to_string_lossy().into_owned());

        runner.run(&GitCommandSpec::new(parent, args))?;
        Self::open(target, runner)
    }

    pub fn list_remote_branches_for_url(
        url: &str,
        runner: &SystemGitRunner,
    ) -> GitResult<(Option<String>, Vec<String>)> {
        Self::remote_heads(&std::env::temp_dir(), url, runner)
    }

    pub(super) fn remote_heads(
        cwd: &Path,
        url: &str,
        runner: &SystemGitRunner,
    ) -> GitResult<(Option<String>, Vec<String>)> {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidInput("Repository URL must not be empty".into()));
        }
        let out = runner.run(
            &GitCommandSpec::new(cwd, ["ls-remote", "--symref", "--", trimmed, "HEAD", "refs/heads/*"])
                .with_env("GIT_TERMINAL_PROMPT", "0")
                .silent(),
        )?;
        let mut default = None;
        let mut branches = Vec::new();
        for line in out.stdout_lossy().lines() {
            if let Some(head) = line.strip_prefix("ref: refs/heads/").and_then(|s| s.strip_suffix("\tHEAD")) {
                default = Some(head.to_owned());
            } else if let Some((_, ref_name)) = line.split_once('\t')
                && let Some(branch) = ref_name.trim().strip_prefix("refs/heads/")
                && !branch.is_empty()
            {
                branches.push(branch.to_string());
            }
        }
        branches.sort();
        Ok((default.filter(|name| branches.contains(name)), branches))
    }
}
