use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::{FileChangeKind, FileStatusEntry};
use crate::theme_bridge::color_to_hsla;
use chrono::{DateTime, Local};
use gpui_kit::assets::IconName;
use gpui_kit::{FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px, rems};

pub fn to_chrono_format(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let bytes = pattern.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &pattern[i..];
        if rest.starts_with("yyyy") {
            out.push_str("%Y");
            i += 4;
        } else if rest.starts_with("yy") {
            out.push_str("%y");
            i += 2;
        } else if rest.starts_with("MMMM") {
            out.push_str("%B");
            i += 4;
        } else if rest.starts_with("MMM") {
            out.push_str("%b");
            i += 3;
        } else if rest.starts_with("MM") {
            out.push_str("%m");
            i += 2;
        } else if rest.starts_with("dd") {
            out.push_str("%d");
            i += 2;
        } else if rest.starts_with("HH") {
            out.push_str("%H");
            i += 2;
        } else if rest.starts_with("hh") {
            out.push_str("%I");
            i += 2;
        } else if rest.starts_with("mm") {
            out.push_str("%M");
            i += 2;
        } else if rest.starts_with("ss") {
            out.push_str("%S");
            i += 2;
        } else if rest.starts_with('a') && i + 1 == bytes.len() {
            out.push_str("%p");
            i += 1;
        } else if let Some(ch) = rest.chars().next() {
            if ch == '%' {
                out.push_str("%%");
            } else {
                out.push(ch);
            }
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

pub fn format_human_date(timestamp: i64, date_fmt: &str, time_fmt: &str, verbose: bool) -> String {
    if timestamp <= 0 {
        return String::new();
    }
    let Some(utc) = DateTime::from_timestamp(timestamp, 0) else {
        return String::new();
    };
    let local = utc.with_timezone(&Local);
    let tfmt = to_chrono_format(if time_fmt.trim().is_empty() { "HH:mm" } else { time_fmt });
    let time_s = local.format(&tfmt).to_string();

    if verbose {
        let today = Local::now().date_naive();
        let d = local.date_naive();
        let delta_days = (today - d).num_days();
        if delta_days == 0 {
            return format!("Today {time_s}");
        }
        if delta_days == 1 {
            return format!("Yesterday {time_s}");
        }
        if (2..=6).contains(&delta_days) {
            let weekday = local.format("%A");
            return format!("{weekday} {time_s}");
        }
    }

    let dfmt = to_chrono_format(if date_fmt.trim().is_empty() { "yyyy-MM-dd" } else { date_fmt });
    format!("{} {time_s}", local.format(&dfmt))
}

pub fn format_git_iso_date(raw: &str, date_fmt: &str, time_fmt: &str, verbose: bool) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(dt) = chrono::DateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S %z")
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(trimmed))
    {
        return format_human_date(dt.timestamp(), date_fmt, time_fmt, verbose);
    }
    trimmed.chars().take(16).collect()
}

pub fn format_pattern_example(pattern: &str) -> String {
    let chrono_fmt = to_chrono_format(pattern);
    Local::now().format(&chrono_fmt).to_string()
}

pub fn format_compact_age(timestamp: i64) -> String {
    if timestamp <= 0 {
        return String::new();
    }
    let now = Local::now().timestamp();
    let secs = (now - timestamp).max(0);
    if secs < 3_600 {
        let mins = (secs / 60).max(1);
        format!("{mins}m")
    } else if secs < 86_400 {
        format!("{}h", secs / 3_600)
    } else if secs < 86_400 * 14 {
        format!("{}d", secs / 86_400)
    } else if secs < 86_400 * 60 {
        format!("{}w", secs / (86_400 * 7))
    } else if secs < 86_400 * 365 {
        format!("{}M", secs / (86_400 * 30))
    } else {
        format!("{}y", secs / (86_400 * 365))
    }
}

pub fn author_initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    match parts.as_slice() {
        [] => "?".to_string(),
        [only] => only.chars().take(2).flat_map(char::to_uppercase).collect(),
        [first, .., last] => {
            let mut out = String::with_capacity(2);
            if let Some(c) = first.chars().next() {
                out.extend(c.to_uppercase());
            }
            if let Some(c) = last.chars().next() {
                out.extend(c.to_uppercase());
            }
            if out.is_empty() { "?".to_string() } else { out }
        }
    }
}

pub fn author_badge_color(name: &str, p: &PathFinderPalette) -> Hsla {
    let mut hash: u32 = 2_166_136_261;
    for b in name.as_bytes() {
        hash ^= u32::from(*b);
        hash = hash.wrapping_mul(16_777_619);
    }
    let idx = (hash as usize) % p.graph_lanes.len().max(1);
    color_to_hsla(p.graph_lanes[idx])
}

pub fn render_author_monogram(name: &str, size_px: f32, p: &PathFinderPalette) -> impl IntoElement + use<> {
    let base = author_badge_color(name, p);
    let mut bg = base;
    bg.a = 0.22;
    let mut border = base;
    border.a = 0.55;
    let font_rem = if size_px >= 40.0 {
        rems(1.0)
    } else if size_px >= 24.0 {
        rems(0.75)
    } else {
        rems(0.5625)
    };

    div()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .rounded(px(if size_px >= 40.0 { 6.0 } else { 3.0 }))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .text_size(font_rem)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(base)
        .child(author_initials(name))
}

pub fn format_subject_inline(subject: &str) -> String {
    if !subject.contains('\n') && !subject.contains('\r') {
        return subject.to_string();
    }
    subject.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ↵ ")
}

pub fn file_state_icon_name(kind: FileChangeKind) -> IconName {
    match kind {
        FileChangeKind::Added => IconName::FilePlus,
        FileChangeKind::Modified | FileChangeKind::TypeChanged => IconName::FilePen,
        FileChangeKind::Deleted => IconName::FileMinus,
        FileChangeKind::Renamed | FileChangeKind::Copied => IconName::FileSymlink,
        FileChangeKind::Untracked => IconName::FileCode,
        FileChangeKind::Conflict => IconName::TriangleAlert,
        FileChangeKind::Ignored => IconName::EyeOff,
        FileChangeKind::Unmodified | FileChangeKind::AssumeUnchanged | FileChangeKind::SkipWorktree => {
            IconName::FileText
        }
    }
}

pub fn format_file_state_label(entry: &FileStatusEntry, cat: &Catalog) -> String {
    if entry.is_conflict {
        return cat.t("status.conflict").to_string();
    }
    if entry.is_untracked() {
        if entry.orig_path.is_some() {
            return format!("{} ↔", cat.t("status.untracked"));
        }
        return cat.t("status.untracked").to_string();
    }
    if entry.is_ignored() {
        return cat.t("status.ignored").to_string();
    }
    if entry.is_assume_unchanged() {
        return "Assume Unchanged".to_string();
    }
    if entry.is_skip_worktree() {
        return "Skip-Worktree".to_string();
    }
    let staged = entry.is_staged();
    let unstaged = entry.is_unstaged();
    match (staged, unstaged) {
        (true, true) => format!("{} / {}", entry.index.label(), entry.worktree.label()),
        (true, false) => format!("{} ({})", entry.index.label(), cat.t("status.staged")),
        (false, true) => entry.worktree.label().to_string(),
        (false, false) => cat.t("status.unchanged").to_string(),
    }
}
