use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitNoteEntry {
    pub commit_hash: String,
    pub note_blob: String,
    pub message: String,
}

impl GitRepository {
    pub fn list_notes(&self, namespace: Option<&str>) -> GitResult<Vec<GitNoteEntry>> {
        let mut args = vec!["--no-optional-locks".to_string(), "notes".to_string()];
        if let Some(ns) = namespace
            && !ns.trim().is_empty()
        {
            args.push(format!("--ref={}", ns.trim()));
        }
        args.push("list".to_string());

        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, args).silent())?;
        if !out.success {
            return Ok(Vec::new());
        }

        let mut notes = Vec::new();
        for line in out.stdout_lossy().lines() {
            let mut parts = line.split_whitespace();
            if let (Some(blob), Some(commit)) = (parts.next(), parts.next()) {
                let message = self
                    .get_note(commit, namespace)
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                notes.push(GitNoteEntry {
                    commit_hash: commit.to_string(),
                    note_blob: blob.to_string(),
                    message,
                });
            }
        }
        Ok(notes)
    }

    pub fn get_note(&self, commit: &str, namespace: Option<&str>) -> GitResult<Option<String>> {
        let mut args = vec!["--no-optional-locks".to_string(), "notes".to_string()];
        if let Some(ns) = namespace
            && !ns.trim().is_empty()
        {
            args.push(format!("--ref={}", ns.trim()));
        }
        args.push("show".to_string());
        args.push(commit.to_string());

        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, args).silent())?;
        if out.success {
            Ok(Some(out.stdout_lossy().trim_end().to_string()))
        } else {
            Ok(None)
        }
    }

    pub fn set_note(&self, commit: &str, message: &str, namespace: Option<&str>) -> GitResult<()> {
        let mut args = vec!["notes".to_string()];
        if let Some(ns) = namespace
            && !ns.trim().is_empty()
        {
            args.push(format!("--ref={}", ns.trim()));
        }
        args.extend([
            "add".to_string(),
            "-f".to_string(),
            "-m".to_string(),
            message.to_string(),
            commit.to_string(),
        ]);
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn remove_note(&self, commit: &str, namespace: Option<&str>) -> GitResult<()> {
        let mut args = vec!["notes".to_string()];
        if let Some(ns) = namespace
            && !ns.trim().is_empty()
        {
            args.push(format!("--ref={}", ns.trim()));
        }
        args.extend(["remove".to_string(), commit.to_string()]);
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }
}
