use super::snapshot::BranchHeadInfo;
use super::types::{FileChangeKind, FileStatusEntry, SubmoduleDirtyInfo};

/// Parses `git status --porcelain=v2 --branch --untracked-files=all --ignored=matching -z`.
pub fn parse_porcelain_v2_z(bytes: &[u8]) -> (BranchHeadInfo, Vec<FileStatusEntry>) {
    let mut branch = BranchHeadInfo::default();
    let mut entries = Vec::new();
    let tokens: Vec<&[u8]> = bytes.split(|&b| b == 0).collect();
    let mut i = 0;

    while i < tokens.len() {
        let tok = tokens[i];
        i += 1;
        if tok.is_empty() {
            continue;
        }
        let line = String::from_utf8_lossy(tok);

        if let Some(rest) = line.strip_prefix("# branch.oid ") {
            if rest == "(initial)" {
                branch.is_unborn = true;
                branch.oid = None;
            } else {
                branch.oid = Some(rest.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("# branch.head ") {
            if rest == "(detached)" {
                branch.head_name = None;
            } else {
                branch.head_name = Some(rest.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("# branch.upstream ") {
            branch.upstream = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("# branch.ab ") {
            let mut parts = rest.split_whitespace();
            if let Some(a) = parts.next().and_then(|s| s.strip_prefix('+')) {
                branch.ahead = a.parse().unwrap_or(0);
            }
            if let Some(b) = parts.next().and_then(|s| s.strip_prefix('-')) {
                branch.behind = b.parse().unwrap_or(0);
            }
        } else if let Some(rest) = line.strip_prefix("1 ") {
            // 1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>
            let parts: Vec<&str> = rest.splitn(8, ' ').collect();
            if parts.len() == 8 {
                let xy: Vec<char> = parts[0].chars().collect();
                let (index, worktree) = if xy.len() >= 2 {
                    (
                        FileChangeKind::from_porcelain_char(xy[0]),
                        FileChangeKind::from_porcelain_char(xy[1]),
                    )
                } else {
                    (FileChangeKind::Modified, FileChangeKind::Unmodified)
                };
                let (is_sub, sub_info) = parse_submodule_field(parts[1]);
                entries.push(FileStatusEntry {
                    path: parts[7].to_string(),
                    orig_path: None,
                    index,
                    worktree,
                    is_conflict: false,
                    conflict_code: None,
                    is_submodule: is_sub,
                    submodule: sub_info,
                    size_bytes: None,
                    modified_unix: None,
                });
            }
        } else if let Some(rest) = line.strip_prefix("2 ") {
            // 2 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <X><score> <path>\0<origPath>\0
            let parts: Vec<&str> = rest.splitn(9, ' ').collect();
            if parts.len() == 9 {
                let orig_path = if i < tokens.len() && !tokens[i].is_empty() {
                    let p = String::from_utf8_lossy(tokens[i]).into_owned();
                    i += 1;
                    Some(p)
                } else {
                    None
                };
                let xy: Vec<char> = parts[0].chars().collect();
                let (index, worktree) = if xy.len() >= 2 {
                    (
                        FileChangeKind::from_porcelain_char(xy[0]),
                        FileChangeKind::from_porcelain_char(xy[1]),
                    )
                } else {
                    (FileChangeKind::Renamed, FileChangeKind::Unmodified)
                };
                let (is_sub, sub_info) = parse_submodule_field(parts[1]);
                entries.push(FileStatusEntry {
                    path: parts[8].to_string(),
                    orig_path,
                    index,
                    worktree,
                    is_conflict: false,
                    conflict_code: None,
                    is_submodule: is_sub,
                    submodule: sub_info,
                    size_bytes: None,
                    modified_unix: None,
                });
            }
        } else if let Some(rest) = line.strip_prefix("u ") {
            // u <XY> <sub> <m1> <m2> <m3> <mW> <h1> <h2> <h3> <path>
            let parts: Vec<&str> = rest.splitn(10, ' ').collect();
            if parts.len() == 10 {
                let (is_sub, sub_info) = parse_submodule_field(parts[1]);
                entries.push(FileStatusEntry {
                    path: parts[9].to_string(),
                    orig_path: None,
                    index: FileChangeKind::Conflict,
                    worktree: FileChangeKind::Conflict,
                    is_conflict: true,
                    conflict_code: Some(parts[0].to_string()),
                    is_submodule: is_sub,
                    submodule: sub_info,
                    size_bytes: None,
                    modified_unix: None,
                });
            }
        } else if let Some(path) = line.strip_prefix("? ") {
            entries.push(FileStatusEntry {
                path: path.to_string(),
                orig_path: None,
                index: FileChangeKind::Unmodified,
                worktree: FileChangeKind::Untracked,
                is_conflict: false,
                conflict_code: None,
                is_submodule: false,
                submodule: None,
                size_bytes: None,
                modified_unix: None,
            });
        } else if let Some(path) = line.strip_prefix("! ") {
            entries.push(FileStatusEntry {
                path: path.to_string(),
                orig_path: None,
                index: FileChangeKind::Unmodified,
                worktree: FileChangeKind::Ignored,
                is_conflict: false,
                conflict_code: None,
                is_submodule: false,
                submodule: None,
                size_bytes: None,
                modified_unix: None,
            });
        }
    }

    (branch, entries)
}

fn parse_submodule_field(s: &str) -> (bool, Option<SubmoduleDirtyInfo>) {
    let bytes = s.as_bytes();
    if bytes.len() == 4 && bytes[0] == b'S' {
        (
            true,
            Some(SubmoduleDirtyInfo {
                commit_changed: bytes[1] == b'C',
                tracked_changes: bytes[2] == b'M',
                untracked_changes: bytes[3] == b'U',
            }),
        )
    } else {
        (false, None)
    }
}
