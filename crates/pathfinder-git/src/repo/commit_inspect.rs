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
                [
                    "--no-optional-locks",
                    "log",
                    "-1",
                    "--format=%G?\x1f%GS",
                    commit_hash,
                ],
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
        let first = match self.run_commit_diff_tree(commit_hash, true) {
            Ok(files) => files,
            Err(_) => {
                std::thread::sleep(std::time::Duration::from_millis(40));
                self.run_commit_diff_tree(commit_hash, true)?
            }
        };
        if !first.is_empty() {
            return Ok(first);
        }
        // Fallback without `--first-parent` for merge commits whose diff vs parent 1 is empty.
        self.run_commit_diff_tree(commit_hash, false)
    }

    fn run_commit_diff_tree(
        &self,
        commit_hash: &str,
        first_parent: bool,
    ) -> GitResult<Vec<CommitFileChange>> {
        let mut args = vec![
            "--no-optional-locks",
            "diff-tree",
            "--no-commit-id",
            "--name-status",
            "-m",
        ];
        if first_parent {
            args.push("--first-parent");
        }
        args.extend(["-r", "--root", "-M", "-z", commit_hash]);
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, args).silent())?;
        Ok(parse_diff_tree_z(&out.stdout))
    }
}

fn parse_diff_tree_z(raw: &[u8]) -> Vec<CommitFileChange> {
    let tokens: Vec<&[u8]> = raw.split(|&b| b == 0).collect();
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
    files.sort_by(|a, b| {
        a.path
            .to_lowercase()
            .cmp(&b.path.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    files
}
