use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BisectStepOutput {
    pub message: String,
    pub first_bad_commit: Option<String>,
}

impl GitRepository {
    pub fn bisect_start(&self, bad_ref: &str, good_ref: &str) -> GitResult<BisectStepOutput> {
        let out = self.runner().run(&GitCommandSpec::new(
            self.root(),
            ["bisect", "start", bad_ref, good_ref],
        ))?;
        Ok(parse_bisect_output(&format!(
            "{}\n{}",
            out.stdout_lossy(),
            out.stderr_lossy()
        )))
    }

    pub fn bisect_good(&self, rev: Option<&str>) -> GitResult<BisectStepOutput> {
        let mut args = vec!["bisect".to_string(), "good".to_string()];
        if let Some(r) = rev
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        let out = self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(parse_bisect_output(&format!(
            "{}\n{}",
            out.stdout_lossy(),
            out.stderr_lossy()
        )))
    }

    pub fn bisect_bad(&self, rev: Option<&str>) -> GitResult<BisectStepOutput> {
        let mut args = vec!["bisect".to_string(), "bad".to_string()];
        if let Some(r) = rev
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        let out = self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(parse_bisect_output(&format!(
            "{}\n{}",
            out.stdout_lossy(),
            out.stderr_lossy()
        )))
    }

    pub fn bisect_skip(&self) -> GitResult<BisectStepOutput> {
        let out = self
            .runner()
            .run(&GitCommandSpec::new(self.root(), ["bisect", "skip"]))?;
        Ok(parse_bisect_output(&format!(
            "{}\n{}",
            out.stdout_lossy(),
            out.stderr_lossy()
        )))
    }

    pub fn bisect_reset(&self) -> GitResult<()> {
        self.runner()
            .run(&GitCommandSpec::new(self.root(), ["bisect", "reset"]))?;
        Ok(())
    }

    pub fn bisect_log(&self) -> GitResult<String> {
        let out = self
            .runner()
            .run(&GitCommandSpec::new(self.root(), ["bisect", "log"]).silent())?;
        Ok(out.stdout_lossy())
    }
}

fn parse_bisect_output(text: &str) -> BisectStepOutput {
    let first_bad_commit = text.lines().find_map(|line| {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_suffix(" is the first bad commit")
            .or_else(|| trimmed.strip_suffix(" is the first 'bad' commit"))?;
        let hash = rest.trim();
        (hash.len() >= 7 && hash.chars().all(|c| c.is_ascii_hexdigit())).then(|| hash.to_string())
    });
    BisectStepOutput {
        message: text.trim().to_string(),
        first_bad_commit,
    }
}
