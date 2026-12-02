use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RerereStatus {
    pub enabled: bool,
    pub recorded_entries: usize,
    pub active_conflicts: Vec<String>,
}

impl GitRepository {
    pub fn rerere_status(&self) -> GitResult<RerereStatus> {
        let enabled = self
            .config_get("rerere.enabled")?
            .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");

        let rr_cache = self.git_dir.join("rr-cache");
        let recorded_entries = std::fs::read_dir(&rr_cache)
            .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).count())
            .unwrap_or(0);

        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["rerere", "status"]).silent())?;
        let active_conflicts = if out.success {
            out.stdout_lossy()
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        } else {
            Vec::new()
        };

        Ok(RerereStatus {
            enabled,
            recorded_entries,
            active_conflicts,
        })
    }

    pub fn rerere_set_enabled(&self, enabled: bool) -> GitResult<()> {
        self.config_set_local("rerere.enabled", if enabled { "true" } else { "false" })
    }

    pub fn rerere_diff(&self) -> GitResult<String> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["rerere", "diff"]).silent())?;
        Ok(out.stdout_lossy())
    }

    pub fn rerere_forget(&self, rel_path: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["rerere", "forget", rel_path],
        ))?;
        Ok(())
    }

    pub fn rerere_gc(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["rerere", "gc"]))?;
        Ok(())
    }
}
