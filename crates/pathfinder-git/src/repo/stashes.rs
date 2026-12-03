use crate::diff::{FileDiff, parse_unified_diff};
use crate::error::GitResult;
use crate::repo::{GitRepository, StashEntry, StashSaveOptions};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn list_stashes(&self) -> GitResult<Vec<StashEntry>> {
        let fmt = "%gd\x1f%H\x1f%gs\x1f%ci\x1e";
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "stash",
                    "list",
                    &format!("--format={fmt}"),
                ],
            )
            .silent(),
        )?;
        let raw = out.stdout_lossy();
        let mut stashes = Vec::new();
        for (idx, rec) in raw.split('\x1e').enumerate() {
            let trimmed = rec.trim_matches(|c| c == '\n' || c == '\r');
            if trimmed.is_empty() {
                continue;
            }
            let f: Vec<&str> = trimmed.split('\x1f').collect();
            if f.len() < 4 {
                continue;
            }
            let (branch_hint, msg) = split_stash_message(f[2]);
            stashes.push(StashEntry {
                index: idx,
                selector: f[0].to_string(),
                hash: f[1].to_string(),
                branch_hint,
                message: msg,
                date: f[3].to_string(),
            });
        }
        Ok(stashes)
    }

    pub fn save_stash(&self, opts: &StashSaveOptions) -> GitResult<()> {
        let mut args = vec!["stash".to_string(), "push".to_string()];
        if opts.include_untracked {
            args.push("--include-untracked".to_string());
        }
        if opts.keep_index {
            args.push("--keep-index".to_string());
        }
        if let Some(m) = &opts.message
            && !m.trim().is_empty()
        {
            args.push("-m".to_string());
            args.push(m.trim().to_string());
        }
        if !opts.paths.is_empty() {
            args.push("--".to_string());
            args.extend(opts.paths.iter().cloned());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn show_stash_diff(&self, selector: &str) -> GitResult<Vec<FileDiff>> {
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "stash",
                    "show",
                    "-p",
                    "--no-ext-diff",
                    "--include-untracked",
                    selector,
                ],
            )
            .silent(),
        )?;
        Ok(parse_unified_diff(&out.stdout_lossy(), true))
    }

    pub fn apply_stash(&self, selector: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["stash", "apply", selector],
        ))?;
        Ok(())
    }

    pub fn pop_stash(&self, selector: &str) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["stash", "pop", selector]))?;
        Ok(())
    }

    pub fn drop_stash(&self, selector: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["stash", "drop", selector],
        ))?;
        Ok(())
    }

    pub fn clear_stashes(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["stash", "clear"]))?;
        Ok(())
    }

    pub fn branch_from_stash(&self, branch_name: &str, selector: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["stash", "branch", branch_name, selector],
        ))?;
        Ok(())
    }

    /// Renames an existing stash entry's description while keeping its exact commit object.
    pub fn rename_stash(&self, selector: &str, new_message: &str) -> GitResult<()> {
        let msg = new_message.trim();
        if msg.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "stash message cannot be empty".to_string(),
            ));
        }
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["rev-parse", "--verify", selector]).silent())?;
        let sha = out.stdout_lossy().trim().to_string();
        self.drop_stash(selector)?;
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["stash", "store", "-m", msg, &sha],
        ))?;
        Ok(())
    }
}

fn split_stash_message(raw: &str) -> (String, String) {
    if let Some((prefix, msg)) = raw.split_once(": ") {
        let branch = prefix
            .strip_prefix("WIP on ")
            .or_else(|| prefix.strip_prefix("On "))
            .unwrap_or(prefix)
            .to_string();
        (branch, msg.to_string())
    } else {
        (String::new(), raw.to_string())
    }
}
