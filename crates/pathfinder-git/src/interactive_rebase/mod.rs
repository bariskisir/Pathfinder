mod execute;

use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaseAction {
    Pick,
    Reword,
    Edit,
    Squash,
    Fixup,
    Drop,
}

impl RebaseAction {
    pub fn keyword(self) -> &'static str {
        match self {
            RebaseAction::Pick => "pick",
            RebaseAction::Reword => "reword",
            RebaseAction::Edit => "edit",
            RebaseAction::Squash => "squash",
            RebaseAction::Fixup => "fixup",
            RebaseAction::Drop => "drop",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RebaseAction::Pick => "Pick",
            RebaseAction::Reword => "Reword",
            RebaseAction::Edit => "Edit",
            RebaseAction::Squash => "Squash",
            RebaseAction::Fixup => "Fixup",
            RebaseAction::Drop => "Drop",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebaseTodoItem {
    pub action: RebaseAction,
    pub hash: String,
    pub short_hash: String,
    pub subject: String,
    /// Optional replacement commit message used when action is `Reword` or `Squash`.
    pub new_message: Option<String>,
}

/// Renders a standard Git rebase todo list (oldest commit first).
pub fn format_rebase_todo(items: &[RebaseTodoItem]) -> String {
    let mut out = String::new();
    for item in items {
        let subj = item.subject.replace('\n', " ");
        out.push_str(&format!(
            "{} {} {}\n",
            item.action.keyword(),
            item.hash,
            subj
        ));
    }
    out
}

/// Converts a host path into a forward-slash POSIX path compatible with both
/// Unix `/bin/sh` and Git for Windows MSYS2 `sh.exe`.
pub(super) fn to_sh_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

impl GitRepository {
    /// Lists commits in `base_ref..HEAD` (or all commits from root when `base_ref == "--root"`)
    /// ordered oldest-first ready for visual Interactive Rebase.
    pub fn prepare_interactive_rebase(&self, base_ref: &str) -> GitResult<Vec<RebaseTodoItem>> {
        let mut args = vec![
            "log".to_string(),
            "--reverse".to_string(),
            "--format=%H\x1f%h\x1f%s".to_string(),
        ];
        if base_ref == "--root" {
            args.push("HEAD".to_string());
        } else {
            args.push(format!("{base_ref}..HEAD"));
        }
        let out = self
            .runner()
            .run(&GitCommandSpec::new(self.root(), args).silent())?;
        let mut items = Vec::new();
        for line in out.stdout_lossy().lines() {
            let trimmed = line.trim_matches(|c| c == '\r' || c == '\n');
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.split('\x1f').collect();
            if parts.len() >= 3 {
                items.push(RebaseTodoItem {
                    action: RebaseAction::Pick,
                    hash: parts[0].to_string(),
                    short_hash: parts[1].to_string(),
                    subject: parts[2].to_string(),
                    new_message: None,
                });
            }
        }
        Ok(items)
    }
}
