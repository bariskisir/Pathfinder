use super::{RefDecoration, RefKind};

/// Parses Git `%D` decoration string (e.g. `HEAD -> main, origin/main, tag: v1.0.0`).
pub fn parse_ref_decorations(raw: &str) -> Vec<RefDecoration> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for part in trimmed.split(", ") {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if let Some(branch) = token.strip_prefix("HEAD -> ") {
            let name = branch.strip_prefix("refs/heads/").unwrap_or(branch);
            out.push(RefDecoration {
                name: name.to_string(),
                kind: RefKind::LocalBranch,
                is_current: true,
            });
        } else if token == "HEAD" {
            out.push(RefDecoration {
                name: "HEAD".to_string(),
                kind: RefKind::Head,
                is_current: true,
            });
        } else if let Some(tag) = token.strip_prefix("tag: ") {
            let name = tag.strip_prefix("refs/tags/").unwrap_or(tag);
            out.push(RefDecoration {
                name: name.to_string(),
                kind: RefKind::Tag,
                is_current: false,
            });
        } else if let Some(local) = token.strip_prefix("refs/heads/") {
            out.push(RefDecoration {
                name: local.to_string(),
                kind: RefKind::LocalBranch,
                is_current: false,
            });
        } else if let Some(remote) = token.strip_prefix("refs/remotes/") {
            out.push(RefDecoration {
                name: remote.to_string(),
                kind: RefKind::RemoteBranch,
                is_current: false,
            });
        } else if let Some(tag) = token.strip_prefix("refs/tags/") {
            out.push(RefDecoration {
                name: tag.to_string(),
                kind: RefKind::Tag,
                is_current: false,
            });
        } else if token.contains('/') && !token.starts_with("refs/") {
            // Short-form fallback for callers without `--decorate=full`.
            out.push(RefDecoration {
                name: token.to_string(),
                kind: RefKind::RemoteBranch,
                is_current: false,
            });
        } else {
            out.push(RefDecoration {
                name: token.to_string(),
                kind: RefKind::LocalBranch,
                is_current: false,
            });
        }
    }
    out
}
