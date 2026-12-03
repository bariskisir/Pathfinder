use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;

impl GitRepository {
    /// Lists tracked files marked `--assume-unchanged` via `git ls-files -v -z`.
    pub fn list_assume_unchanged(&self) -> GitResult<Vec<String>> {
        self.list_ls_files_flag(|flag| flag.is_ascii_lowercase())
    }

    /// Lists tracked files marked `--skip-worktree` via `git ls-files -v -z`.
    pub fn list_skip_worktree(&self) -> GitResult<Vec<String>> {
        self.list_ls_files_flag(|flag| flag == b'S')
    }

    fn list_ls_files_flag<F>(&self, pred: F) -> GitResult<Vec<String>>
    where
        F: Fn(u8) -> bool,
    {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(&self.root, ["--no-optional-locks", "ls-files", "-v", "-z"])
                .silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut res = Vec::new();
        for tok in out.stdout.split(|&b| b == 0) {
            if tok.len() >= 3 && tok[1] == b' ' && pred(tok[0]) {
                res.push(String::from_utf8_lossy(&tok[2..]).into_owned());
            }
        }
        Ok(res)
    }

    /// Normalizes line endings of `paths` according to repository `core.autocrlf` / `core.eol`
    /// and renormalizes index entries so spurious EOL diffs disappear cleanly.
    pub fn fix_line_endings(&self, paths: &[String]) -> GitResult<usize> {
        if paths.is_empty() {
            return Ok(0);
        }
        let autocrlf = self
            .config_get("core.autocrlf")
            .ok()
            .flatten()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let eol_cfg = self
            .config_get("core.eol")
            .ok()
            .flatten()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let use_crlf = autocrlf == "true" || eol_cfg == "crlf";

        let mut changed = 0usize;
        for rel in paths {
            let full = self.root.join(rel);
            let Ok(bytes) = fs::read(&full) else {
                continue;
            };
            if bytes.contains(&0) {
                continue;
            }
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let normalized_lf = text.replace("\r\n", "\n").replace('\r', "\n");
            let final_text = if use_crlf {
                normalized_lf.replace('\n', "\r\n")
            } else {
                normalized_lf
            };
            if final_text != text {
                fs::write(&full, final_text)?;
                changed += 1;
            }
        }

        let mut args = vec![
            "add".to_string(),
            "--renormalize".to_string(),
            "--".to_string(),
        ];
        args.extend(paths.iter().cloned());
        let _ = self.runner.run_raw(&GitCommandSpec::new(&self.root, args));
        Ok(changed)
    }

    /// Fixes a case-only rename on case-insensitive filesystems via a two-step `git mv`.
    pub fn fix_case_change(&self, old_rel: &str, new_rel: &str) -> GitResult<()> {
        let old_rel = old_rel.trim();
        let new_rel = new_rel.trim();
        if old_rel.is_empty() || new_rel.is_empty() {
            return Err(GitError::InvalidInput(
                "source and target paths cannot be empty".into(),
            ));
        }
        if old_rel == new_rel {
            return Ok(());
        }
        if old_rel.eq_ignore_ascii_case(new_rel) {
            let tmp = format!("{old_rel}.pf_case_tmp");
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["mv", "-f", "--", old_rel, &tmp],
            ))?;
            if let Err(e) = self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["mv", "-f", "--", &tmp, new_rel],
            )) {
                let _ = self.runner.run_raw(&GitCommandSpec::new(
                    &self.root,
                    ["mv", "-f", "--", &tmp, old_rel],
                ));
                return Err(e);
            }
            Ok(())
        } else {
            self.rename_file(old_rel, new_rel)
        }
    }

    /// Recreates conflict markers for conflicted or recently resolved files (`git checkout -m`).
    pub fn recreate_conflict(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["checkout".to_string(), "-m".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }
}
