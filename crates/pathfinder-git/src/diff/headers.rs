use super::types::FileDiff;

pub(super) fn apply_file_header_line(file: &mut FileDiff, line: &str) -> bool {
    if let Some(mode) = line.strip_prefix("new file mode ") {
        file.is_new_file = true;
        file.new_mode = Some(mode.to_string());
        return true;
    }
    if let Some(mode) = line.strip_prefix("deleted file mode ") {
        file.is_deleted_file = true;
        file.old_mode = Some(mode.to_string());
        return true;
    }
    if let Some(mode) = line.strip_prefix("old mode ") {
        file.old_mode = Some(mode.to_string());
        return true;
    }
    if let Some(mode) = line.strip_prefix("new mode ") {
        file.new_mode = Some(mode.to_string());
        return true;
    }
    if let Some(from) = line.strip_prefix("rename from ") {
        file.is_renamed = true;
        file.old_path = from.to_string();
        return true;
    }
    if let Some(to) = line.strip_prefix("rename to ") {
        file.is_renamed = true;
        file.new_path = to.to_string();
        return true;
    }
    if line.starts_with("Binary files ") || line == "GIT binary patch" {
        file.is_binary = true;
        return true;
    }
    if let Some(p) = line.strip_prefix("--- ") {
        let cleaned = strip_ab_prefix(p);
        if cleaned == "/dev/null" {
            file.is_new_file = true;
        } else {
            file.old_path = cleaned;
        }
        return true;
    }
    if let Some(p) = line.strip_prefix("+++ ") {
        let cleaned = strip_ab_prefix(p);
        if cleaned == "/dev/null" {
            file.is_deleted_file = true;
        } else {
            file.new_path = cleaned;
        }
        return true;
    }
    false
}

pub(super) fn strip_ab_prefix(p: &str) -> String {
    let trimmed = p.trim_matches('"');
    if let Some(rest) = trimmed.strip_prefix("a/") {
        rest.to_string()
    } else if let Some(rest) = trimmed.strip_prefix("b/") {
        rest.to_string()
    } else {
        trimmed.to_string()
    }
}

pub(super) fn parse_diff_git_header(rest: &str) -> (String, String) {
    if let Some(idx) = rest.find(" b/") {
        let a = rest[..idx].strip_prefix("a/").unwrap_or(&rest[..idx]);
        let b = &rest[idx + 3..];
        (a.to_string(), b.to_string())
    } else {
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() >= 2 {
            (strip_ab_prefix(parts[0]), strip_ab_prefix(parts[1]))
        } else {
            (rest.to_string(), rest.to_string())
        }
    }
}

pub(super) fn parse_hunk_header(line: &str) -> Option<(u32, u32, u32, u32)> {
    // Format: @@ -old_start[,old_lines] +new_start[,new_lines] @@ ...
    let rest = line.strip_prefix("@@ ")?;
    let end = rest.find(" @@")?;
    let range_str = &rest[..end];
    let mut parts = range_str.split_whitespace();
    let old_part = parts.next()?.strip_prefix('-')?;
    let new_part = parts.next()?.strip_prefix('+')?;
    let (os, ol) = parse_range(old_part)?;
    let (ns, nl) = parse_range(new_part)?;
    Some((os, ol, ns, nl))
}

fn parse_range(s: &str) -> Option<(u32, u32)> {
    if let Some((a, b)) = s.split_once(',') {
        Some((a.parse().ok()?, b.parse().ok()?))
    } else {
        Some((s.parse().ok()?, 1))
    }
}
