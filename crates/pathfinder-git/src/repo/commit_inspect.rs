use crate::error::GitResult;
use crate::repo::{CommitFileChange, CommitSignatureInfo, GitRepository};
use crate::runner::GitCommandSpec;
use crate::status::FileChangeKind;
use std::fs;
use std::path::PathBuf;

impl GitRepository {
    /// Reads the configured `commit.template` file (or `.gitmessage` in repo root if present).
    pub fn read_commit_template(&self) -> Option<String> {
        let tpl_out = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["config", "--path", "--get", "commit.template"])
                    .silent(),
            )
            .ok();
        if let Some(out) = tpl_out
            && out.success
        {
            let tpl_path = out.stdout_lossy().trim().to_string();
            if !tpl_path.is_empty() {
                let path = PathBuf::from(&tpl_path);
                let resolved = if path.is_absolute() {
                    path
                } else {
                    self.root.join(path)
                };
                if let Ok(raw) = fs::read_to_string(resolved) {
                    return Some(raw);
                }
            }
        }
        let repo_default = self.root.join(".gitmessage");
        fs::read_to_string(repo_default).ok()
    }

    /// Reads cryptographic signature verification metadata (`%G?` / `%GS`) for a commit.
    pub fn commit_signature(&self, commit_hash: &str) -> GitResult<CommitSignatureInfo> {
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                ["log", "-1", "--format=%G?\x1f%GS", commit_hash],
            )
            .silent(),
        )?;
        let raw = out.stdout_lossy();
        let trimmed = raw.trim();
        let (code, signer) = trimmed.split_once('\x1f').unwrap_or((trimmed, ""));
        Ok(CommitSignatureInfo {
            status_code: code.to_string(),
            signer: signer.to_string(),
        })
    }

    pub fn commit_changed_files(&self, commit_hash: &str) -> GitResult<Vec<CommitFileChange>> {
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "diff-tree",
                    "--no-commit-id",
                    "--name-status",
                    "-m",
                    "--first-parent",
                    "-r",
                    "--root",
                    "-M",
                    "-z",
                    commit_hash,
                ],
            )
            .silent(),
        )?;
        let tokens: Vec<&[u8]> = out.stdout.split(|&b| b == 0).collect();
        let mut files = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            if tokens[i].is_empty() {
                i += 1;
                continue;
            }
            let status_str = String::from_utf8_lossy(tokens[i]);
            i += 1;
            let code = status_str.chars().next().unwrap_or('M');
            match code {
                'R' | 'C' => {
                    if i + 1 < tokens.len() {
                        let orig = String::from_utf8_lossy(tokens[i]).into_owned();
                        let new_p = String::from_utf8_lossy(tokens[i + 1]).into_owned();
                        i += 2;
                        files.push(CommitFileChange {
                            path: new_p,
                            orig_path: Some(orig),
                            status: if code == 'R' {
                                FileChangeKind::Renamed
                            } else {
                                FileChangeKind::Copied
                            },
                        });
                    }
                }
                _ => {
                    if i < tokens.len() {
                        let p = String::from_utf8_lossy(tokens[i]).into_owned();
                        i += 1;
                        let kind = match code {
                            'A' => FileChangeKind::Added,
                            'D' => FileChangeKind::Deleted,
                            'T' => FileChangeKind::TypeChanged,
                            _ => FileChangeKind::Modified,
                        };
                        files.push(CommitFileChange {
                            path: p,
                            orig_path: None,
                            status: kind,
                        });
                    }
                }
            }
        }
        Ok(files)
    }
}
