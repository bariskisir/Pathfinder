use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn subtree_add(
        &self,
        prefix: &str,
        repository: &str,
        refspec: &str,
        squash: bool,
    ) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        let mut args = vec![
            "subtree".to_string(),
            "add".to_string(),
            "--prefix".to_string(),
            prefix.trim().to_string(),
            repository.trim().to_string(),
            refspec.trim().to_string(),
        ];
        if squash {
            args.push("--squash".to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn subtree_pull(
        &self,
        prefix: &str,
        repository: &str,
        refspec: &str,
        squash: bool,
    ) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        let mut args = vec![
            "subtree".to_string(),
            "pull".to_string(),
            "--prefix".to_string(),
            prefix.trim().to_string(),
            repository.trim().to_string(),
            refspec.trim().to_string(),
        ];
        if squash {
            args.push("--squash".to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn subtree_push(&self, prefix: &str, repository: &str, refspec: &str) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            [
                "subtree",
                "push",
                "--prefix",
                prefix.trim(),
                repository.trim(),
                refspec.trim(),
            ],
        ))?;
        Ok(())
    }

    pub fn subtree_split(&self, prefix: &str, target_branch: &str) -> GitResult<String> {
        validate_subtree_prefix(prefix)?;
        let out = self.runner.run(&GitCommandSpec::new(
            &self.root,
            [
                "subtree",
                "split",
                "--prefix",
                prefix.trim(),
                "-b",
                target_branch.trim(),
            ],
        ))?;
        Ok(out.stdout_lossy().trim().to_string())
    }

    /// Discovers existing subtree prefixes from `git-subtree-dir:` commit trailers.
    pub fn list_subtrees(&self) -> GitResult<Vec<SubtreeEntry>> {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "log",
                    "--grep=^git-subtree-dir:",
                    "--format=%x1e%B",
                    "-n",
                    "200",
                ],
            )
            .silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut seen = std::collections::HashSet::new();
        let mut entries = Vec::new();
        for msg in out.stdout_lossy().split('\x1e') {
            let mut prefix: Option<String> = None;
            let mut split_commit: Option<String> = None;
            for line in msg.lines() {
                let trimmed = line.trim();
                if let Some(dir) = trimmed.strip_prefix("git-subtree-dir:") {
                    let clean = dir.trim().trim_end_matches('/').to_string();
                    if !clean.is_empty() {
                        prefix = Some(clean);
                    }
                } else if let Some(sha) = trimmed.strip_prefix("git-subtree-split:") {
                    let clean = sha.trim().to_string();
                    if !clean.is_empty() {
                        split_commit = Some(clean);
                    }
                }
            }
            if let Some(dir) = prefix
                && seen.insert(dir.clone())
                && self.root.join(&dir).exists()
            {
                entries.push(SubtreeEntry {
                    prefix: dir,
                    commit: split_commit,
                });
            }
        }
        entries.sort_by(|a, b| a.prefix.cmp(&b.prefix));
        Ok(entries)
    }

    /// Resets the contents of `prefix` to match `target_ref` and commits the updated tree.
    pub fn subtree_reset(&self, prefix: &str, target_ref: &str) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        let prefix_trimmed = prefix.trim().trim_end_matches('/');
        let target = target_ref.trim();
        if target.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "target ref cannot be empty".to_string(),
            ));
        }
        let resolved = self.resolve_full_sha(target)?;
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["rm", "-rf", "--ignore-unmatch", "--", prefix_trimmed],
        ))?;
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            [
                "read-tree",
                &format!("--prefix={prefix_trimmed}/"),
                "-u",
                &resolved,
            ],
        ))?;
        let msg = format!("Reset subtree '{prefix_trimmed}' to {target}");
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["commit", "-m", &msg]))?;
        Ok(())
    }
}

/// Discovered `git subtree` prefix and its latest recorded upstream split commit.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubtreeEntry {
    pub prefix: String,
    pub commit: Option<String>,
}

fn validate_subtree_prefix(prefix: &str) -> GitResult<()> {
    if prefix.trim().is_empty() {
        return Err(GitError::InvalidInput(
            "subtree prefix directory cannot be empty".into(),
        ));
    }
    Ok(())
}
