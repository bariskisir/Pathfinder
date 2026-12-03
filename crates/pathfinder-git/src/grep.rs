use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrepMatch {
    pub path: String,
    pub line_number: u32,
    pub line_text: String,
}

impl GitRepository {
    /// Searches tracked files (or a specific commit ref) using `git grep -n -I`.
    pub fn grep(
        &self,
        query: &str,
        case_insensitive: bool,
        use_regex: bool,
        revision: Option<&str>,
    ) -> GitResult<Vec<GrepMatch>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }

        let mut args = vec![
            "grep".to_string(),
            "-n".to_string(),
            "-I".to_string(),
            "--no-color".to_string(),
        ];
        if case_insensitive {
            args.push("-i".to_string());
        }
        if !use_regex {
            args.push("-F".to_string());
        }
        args.push("-e".to_string());
        args.push(trimmed.to_string());
        if let Some(rev) = revision
            && !rev.trim().is_empty()
        {
            args.push(rev.trim().to_string());
        }

        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, args).silent())?;
        // Exit code 1 means "no matches found" in git grep, which is not an error.
        if !out.success {
            if out.exit_code == Some(1) {
                return Ok(Vec::new());
            }
            return Err(GitError::CommandFailed {
                command: "git grep".to_string(),
                exit_code: out.exit_code,
                stderr: out.stderr_lossy(),
            });
        }

        let mut matches = Vec::new();
        for line in out.stdout_lossy().lines().take(500) {
            let rest = if let Some(rev) = revision.filter(|r| !r.trim().is_empty()) {
                line.strip_prefix(&format!("{}:", rev.trim()))
                    .unwrap_or(line)
            } else {
                line
            };
            let mut parts = rest.splitn(3, ':');
            if let (Some(path), Some(num_str), Some(text)) =
                (parts.next(), parts.next(), parts.next())
            {
                matches.push(GrepMatch {
                    path: path.to_string(),
                    line_number: num_str.parse().unwrap_or(0),
                    line_text: text.to_string(),
                });
            }
        }
        Ok(matches)
    }
}
