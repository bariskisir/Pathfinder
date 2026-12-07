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
        if opts.ignore_eol {
            args.push("--ignore-cr-at-eol".to_string());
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
                if opts.ignore_eol {
                    show_args.push("--ignore-cr-at-eol".to_string());
                }
                show_args.push(hash.clone());
                if let Some(p) = path {
                    show_args.push("--".to_string());
                    show_args.push(p.to_string());
                }
                let out = self
                    .runner
                    .run(&GitCommandSpec::new(&self.root, show_args).silent())?;
                let mut parsed = parse_unified_diff_with_limit(
                    &out.stdout_lossy(),
                    opts.word_level,
                    opts.max_lines,
                );
                if opts.ignore_case {
                    apply_ignore_case_filter(&mut parsed);
                }
                return Ok(parsed);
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
        let mut parsed =
            parse_unified_diff_with_limit(&out.stdout_lossy(), opts.word_level, opts.max_lines);
        if opts.ignore_case {
            apply_ignore_case_filter(&mut parsed);
        }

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

/// Converts paired deletion/addition lines that differ only in letter case into context lines,
/// dropping hunks that become purely context-only.
fn apply_ignore_case_filter(files: &mut Vec<FileDiff>) {
    use crate::diff::{DiffLine, DiffLineKind};
    for fd in files.iter_mut() {
        let mut additions = 0usize;
        let mut deletions = 0usize;
        fd.hunks.retain_mut(|hunk| {
            let mut out: Vec<DiffLine> = Vec::with_capacity(hunk.lines.len());
            let mut i = 0;
            while i < hunk.lines.len() {
                if hunk.lines[i].kind == DiffLineKind::Deletion {
                    let del_start = i;
                    while i < hunk.lines.len() && hunk.lines[i].kind == DiffLineKind::Deletion {
                        i += 1;
                    }
                    let add_start = i;
                    while i < hunk.lines.len() && hunk.lines[i].kind == DiffLineKind::Addition {
                        i += 1;
                    }
                    let dels = &hunk.lines[del_start..add_start];
                    let adds = &hunk.lines[add_start..i];
                    if dels.len() == adds.len()
                        && dels
                            .iter()
                            .zip(adds.iter())
                            .all(|(d, a)| d.content.to_lowercase() == a.content.to_lowercase())
                    {
                        for (d, a) in dels.iter().zip(adds.iter()) {
                            out.push(DiffLine {
                                kind: DiffLineKind::Context,
                                old_lineno: d.old_lineno,
                                new_lineno: a.new_lineno,
                                content: a.content.clone(),
                                inline_spans: Vec::new(),
                                has_cr: a.has_cr,
                            });
                        }
                    } else {
                        deletions += dels.len();
                        additions += adds.len();
                        out.extend_from_slice(dels);
                        out.extend_from_slice(adds);
                    }
                } else {
                    if hunk.lines[i].kind == DiffLineKind::Addition {
                        additions += 1;
                    }
                    out.push(hunk.lines[i].clone());
                    i += 1;
                }
            }
            let has_change = out
                .iter()
                .any(|l| matches!(l.kind, DiffLineKind::Addition | DiffLineKind::Deletion));
            hunk.lines = out;
            has_change
        });
        fd.additions = additions;
        fd.deletions = deletions;
    }
    files.retain(|fd| fd.is_binary || fd.is_new_file || fd.is_deleted_file || !fd.hunks.is_empty());
}
