use crate::git::diff::FileDiff;
use crate::git::error::GitResult;
use crate::git::patch::{PartialPatchAction, build_hunk_patch, build_lines_patch};
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use std::fs;

impl GitRepository {
    pub fn stage_files(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["add".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub fn stage_all(&self) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(&self.root, ["add", "-A"]))?;
        Ok(())
    }

    pub fn unstage_files(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let has_head = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["--no-optional-locks", "rev-parse", "--verify", "HEAD"])
                    .silent(),
            )?
            .success;

        let mut args = if has_head {
            vec!["reset".to_string(), "HEAD".to_string(), "--".to_string()]
        } else {
            vec!["rm".to_string(), "--cached".to_string(), "-r".to_string(), "--".to_string()]
        };
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub fn unstage_all(&self) -> GitResult<()> {
        let has_head = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["--no-optional-locks", "rev-parse", "--verify", "HEAD"])
                    .silent(),
            )?
            .success;
        if has_head {
            self.runner.run(&GitCommandSpec::new(&self.root, ["reset", "HEAD"]))?;
        } else {
            self.runner.run(&GitCommandSpec::new(&self.root, ["rm", "--cached", "-r", "."]))?;
        }
        Ok(())
    }

    pub fn stage_hunk(&self, file_diff: &FileDiff, hunk_idx: usize) -> GitResult<()> {
        let patch = build_hunk_patch(file_diff, hunk_idx)?;
        self.apply_patch_bytes(patch.as_bytes(), true, false)
    }

    pub fn unstage_hunk(&self, file_diff: &FileDiff, hunk_idx: usize) -> GitResult<()> {
        let patch = build_hunk_patch(file_diff, hunk_idx)?;
        self.apply_patch_bytes(patch.as_bytes(), true, true)
    }

    pub fn discard_hunk(&self, file_diff: &FileDiff, hunk_idx: usize) -> GitResult<()> {
        let patch = build_hunk_patch(file_diff, hunk_idx)?;
        self.apply_patch_bytes(patch.as_bytes(), false, true)
    }

    pub fn stage_lines(
        &self,
        file_diff: &FileDiff,
        hunk_idx: usize,
        selected_line_indices: &[usize],
    ) -> GitResult<()> {
        let patch = build_lines_patch(file_diff, hunk_idx, selected_line_indices, PartialPatchAction::Stage)?;
        self.apply_patch_bytes(patch.as_bytes(), true, false)
    }

    pub fn unstage_lines(
        &self,
        file_diff: &FileDiff,
        hunk_idx: usize,
        selected_line_indices: &[usize],
    ) -> GitResult<()> {
        let patch = build_lines_patch(file_diff, hunk_idx, selected_line_indices, PartialPatchAction::Unstage)?;
        self.apply_patch_bytes(patch.as_bytes(), true, true)
    }

    pub fn discard_lines(
        &self,
        file_diff: &FileDiff,
        hunk_idx: usize,
        selected_line_indices: &[usize],
    ) -> GitResult<()> {
        let patch = build_lines_patch(file_diff, hunk_idx, selected_line_indices, PartialPatchAction::Discard)?;
        self.apply_patch_bytes(patch.as_bytes(), false, true)
    }

    pub(crate) fn apply_selected_lines(
        &self,
        fd: &FileDiff,
        lines: &[(usize, usize)],
        action: PartialPatchAction,
    ) -> GitResult<()> {
        let mut groups = std::collections::BTreeMap::<usize, Vec<usize>>::new();
        for &(h, l) in lines {
            groups.entry(h).or_default().push(l);
        }
        let mut patch = String::new();
        for (h, indices) in groups {
            let part = build_lines_patch(fd, h, &indices, action)?;
            if patch.is_empty() {
                patch = part;
            } else {
                let start =
                    part.find("\n@@ ").ok_or_else(|| crate::git::GitError::InvalidPatch("missing hunk".into()))?;
                patch.push_str(&part[start + 1..]);
            }
        }
        self.apply_patch_bytes(
            patch.as_bytes(),
            action != PartialPatchAction::Discard,
            action != PartialPatchAction::Stage,
        )
    }

    fn apply_patch_bytes(&self, patch: &[u8], cached: bool, reverse: bool) -> GitResult<()> {
        let mut args = vec!["apply".to_string(), "--unidiff-zero".to_string()];
        if cached {
            args.push("--cached".to_string());
        }
        if reverse {
            args.push("--reverse".to_string());
        }
        args.push("--whitespace=nowarn".to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args).with_stdin(patch.to_vec()))?;
        Ok(())
    }

    pub fn read_index_editor_contents(
        &self,
        rel_path: &str,
    ) -> GitResult<(Option<String>, Option<String>, Option<String>)> {
        let head = self.read_git_object(&format!("HEAD:{rel_path}"));
        let index = self.read_git_object(&format!(":{rel_path}"));
        let worktree = fs::read_to_string(self.root.join(rel_path)).ok();
        Ok((head, index, worktree))
    }

    pub fn write_index_content(&self, rel_path: &str, content: &[u8]) -> GitResult<()> {
        let mode = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["--no-optional-locks", "ls-files", "--stage", "--", rel_path])
                    .literal_paths()
                    .silent(),
            )
            .ok()
            .filter(|o| o.success)
            .and_then(|o| {
                o.stdout_lossy()
                    .split_whitespace()
                    .next()
                    .filter(|m| m.len() == 6 && m.bytes().all(|b| (b'0'..=b'7').contains(&b)))
                    .map(ToString::to_string)
            })
            .unwrap_or_else(|| "100644".to_string());
        let hash_out = self.runner.run(
            &GitCommandSpec::new(&self.root, ["hash-object", "-w", "--stdin"]).with_stdin(content.to_vec()),
        )?;
        let oid = hash_out.stdout_lossy().trim().to_string();
        let cacheinfo = format!("{mode},{oid},{rel_path}");
        self.runner.run(&GitCommandSpec::new(&self.root, ["update-index", "--add", "--cacheinfo", &cacheinfo]))?;
        Ok(())
    }
}
