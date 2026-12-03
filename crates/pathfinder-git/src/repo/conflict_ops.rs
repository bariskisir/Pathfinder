use crate::conflict::{ConflictBlock, ConflictDocument, ConflictResolution};
use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;

impl GitRepository {
    pub fn load_conflict_document(&self, rel_path: &str) -> GitResult<ConflictDocument> {
        let base = self.read_git_object(&format!(":1:{rel_path}"));
        let ours = self.read_git_object(&format!(":2:{rel_path}"));
        let theirs = self.read_git_object(&format!(":3:{rel_path}"));
        let full = self.root.join(rel_path);
        let wt = match fs::read(&full) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(_) => String::new(),
        };
        let mut doc = ConflictDocument::from_working_tree(
            rel_path,
            &wt,
            base.clone(),
            ours.clone(),
            theirs.clone(),
        );
        // Handle delete/modify or markerless conflicts by synthesizing a single conflict block
        // from the Git index stages (`:1:`, `:2:`, `:3:`) so the Conflict Solver remains usable.
        if doc.total_conflicts() == 0 && (ours.is_some() || theirs.is_some()) {
            let to_lines = |opt: &Option<String>| -> Vec<String> {
                opt.as_deref()
                    .map(|s| {
                        s.lines()
                            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
                            .collect()
                    })
                    .unwrap_or_default()
            };
            doc.blocks = vec![ConflictBlock::Conflict {
                id: 0,
                ours_label: if ours.is_some() {
                    "HEAD (ours)".to_string()
                } else {
                    "HEAD (deleted)".to_string()
                },
                theirs_label: if theirs.is_some() {
                    "incoming (theirs)".to_string()
                } else {
                    "incoming (deleted)".to_string()
                },
                base_lines: base.as_ref().map(|_| to_lines(&base)),
                ours_lines: to_lines(&ours),
                theirs_lines: to_lines(&theirs),
                resolution: ConflictResolution::Unresolved,
            }];
        }
        Ok(doc)
    }

    pub fn save_conflict_resolution(
        &self,
        rel_path: &str,
        resolved_content: &str,
        stage_as_resolved: bool,
    ) -> GitResult<()> {
        let full = self.root.join(rel_path);
        if let Some(parent) = full.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full, resolved_content)?;
        if stage_as_resolved {
            self.stage_files(&[rel_path.to_string()])?;
        }
        Ok(())
    }

    /// Resolves an unmerged file using `--ours` or `--theirs`, properly handling
    /// delete/modify (`DU`/`UD`/`DD`) and add/add (`AA`/`AU`/`UA`) conflicts.
    pub fn resolve_conflict_side(&self, rel_path: &str, use_theirs: bool) -> GitResult<()> {
        let stage = if use_theirs { 3 } else { 2 };
        let stage_exists = self
            .runner
            .run_raw(
                &GitCommandSpec::new(
                    &self.root,
                    ["cat-file", "-e", &format!(":{stage}:{rel_path}")],
                )
                .silent(),
            )?
            .success;

        if !stage_exists {
            // Chosen side deleted (or never added) this path: remove it from index and working tree.
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["rm", "-f", "--", rel_path],
            ))?;
            return Ok(());
        }

        let flag = if use_theirs { "--theirs" } else { "--ours" };
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["checkout", flag, "--", rel_path],
        ))?;
        self.stage_files(&[rel_path.to_string()])?;
        Ok(())
    }
}
