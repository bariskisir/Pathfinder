use crate::diff::{
    DiffOptions, DiffScope, FileDiff, build_untracked_file_diff_limited,
    parse_unified_diff_with_limit,
};
use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs::File;
use std::io::Read;

/// Maximum bytes read when previewing an untracked file in the Changes pane.
const MAX_UNTRACKED_PREVIEW_BYTES: u64 = 256 * 1024;

/// Well-known empty tree SHA-1 used when diffing against HEAD in an unborn repository.
const EMPTY_TREE_SHA: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

impl GitRepository {
    pub fn diff(
        &self,
        scope: &DiffScope,
        path: Option<&str>,
        opts: &DiffOptions,
    ) -> GitResult<Vec<FileDiff>> {
        let mut args = vec![
            "--no-optional-locks".to_string(),
            "diff".to_string(),
            format!("-U{}", opts.context_lines),
            "--no-ext-diff".to_string(),
            "--find-renames".to_string(),
        ];
        if opts.ignore_whitespace {
            args.push("-w".to_string());
        }

        match scope {
            DiffScope::WorkingTreeVsIndex => {}
            DiffScope::IndexVsHead => {
                args.push("--cached".to_string());
            }
            DiffScope::WorkingTreeVsHead => {
                let has_head = self
                    .runner
                    .run_raw(
                        &GitCommandSpec::new(&self.root, ["rev-parse", "--verify", "HEAD"])
                            .silent(),
                    )?
                    .success;
                args.push(if has_head { "HEAD" } else { EMPTY_TREE_SHA }.to_string());
            }
            DiffScope::Commit(hash) => {
                let mut show_args = vec![
                    "--no-optional-locks".to_string(),
                    "show".to_string(),
                    "--format=".to_string(),
                    "-m".to_string(),
                    "--first-parent".to_string(),
                    "--patch".to_string(),
                    format!("-U{}", opts.context_lines),
                    "--no-ext-diff".to_string(),
                    "--find-renames".to_string(),
                ];
                if opts.ignore_whitespace {
                    show_args.push("-w".to_string());
                }
                show_args.push(hash.clone());
                if let Some(p) = path {
                    show_args.push("--".to_string());
                    show_args.push(p.to_string());
                }
                let out = self
                    .runner
                    .run(&GitCommandSpec::new(&self.root, show_args).silent())?;
                return Ok(parse_unified_diff_with_limit(
                    &out.stdout_lossy(),
                    opts.word_level,
                    opts.max_lines,
                ));
            }
            DiffScope::Range { base, target } => {
                args.push(format!("{base}..{target}"));
            }
        }

        if let Some(p) = path {
            args.push("--".to_string());
            args.push(p.to_string());
        }

        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, args).silent())?;
        let parsed =
            parse_unified_diff_with_limit(&out.stdout_lossy(), opts.word_level, opts.max_lines);

        if parsed.is_empty()
            && matches!(
                scope,
                DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead
            )
            && let Some(rel) = path
        {
            let is_tracked = self
                .runner
                .run_raw(
                    &GitCommandSpec::new(&self.root, ["ls-files", "--error-unmatch", "--", rel])
                        .silent(),
                )?
                .success;
            if !is_tracked {
                let full = self.root.join(rel);
                if full.is_file()
                    && let Ok(file) = File::open(&full)
                {
                    let total_size = file.metadata().map(|m| m.len()).unwrap_or(0);
                    let mut bytes = Vec::new();
                    let _ = file
                        .take(MAX_UNTRACKED_PREVIEW_BYTES)
                        .read_to_end(&mut bytes);
                    let is_bin = bytes.iter().take(8000).any(|&b| b == 0);
                    if is_bin {
                        return Ok(vec![FileDiff {
                            old_path: "/dev/null".to_string(),
                            new_path: rel.to_string(),
                            is_binary: true,
                            is_new_file: true,
                            is_deleted_file: false,
                            is_renamed: false,
                            old_mode: None,
                            new_mode: None,
                            hunks: Vec::new(),
                            additions: 0,
                            deletions: 0,
                            truncated: false,
                            total_lines: 0,
                        }]);
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    let mut fd = build_untracked_file_diff_limited(rel, &text, opts.max_lines);
                    if total_size > MAX_UNTRACKED_PREVIEW_BYTES {
                        fd.truncated = true;
                    }
                    return Ok(vec![fd]);
                }
            }
        }

        Ok(parsed)
    }
}
