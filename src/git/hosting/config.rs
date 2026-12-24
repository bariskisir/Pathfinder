use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

fn resolve_git_config_path(repo_path: &Path) -> Option<PathBuf> {
    let dot_git = repo_path.join(".git");
    if dot_git.is_dir() {
        let cfg = dot_git.join("config");
        return cfg.is_file().then_some(cfg);
    }
    if dot_git.is_file() {
        let mut buf = String::new();
        File::open(&dot_git).ok()?.take(16 * 1024).read_to_string(&mut buf).ok()?;
        let gitdir_raw = buf.lines().find_map(|l| {
            let t = l.trim();
            t.strip_prefix("gitdir:").map(str::trim)
        })?;
        let gitdir = {
            let p = Path::new(gitdir_raw);
            if p.is_absolute() { p.to_path_buf() } else { repo_path.join(p) }
        };
        let commondir_file = gitdir.join("commondir");
        if commondir_file.is_file() {
            let mut cbuf = String::new();
            if File::open(&commondir_file)
                .ok()
                .and_then(|f| f.take(4 * 1024).read_to_string(&mut cbuf).ok())
                .is_some()
            {
                let rel = cbuf.trim();
                if !rel.is_empty() {
                    let common = if Path::new(rel).is_absolute() { PathBuf::from(rel) } else { gitdir.join(rel) };
                    let cfg = common.join("config");
                    if cfg.is_file() {
                        return Some(cfg);
                    }
                }
            }
        }
        let cfg = gitdir.join("config");
        if cfg.is_file() {
            return Some(cfg);
        }
    }
    let bare_cfg = repo_path.join("config");
    (bare_cfg.is_file() && repo_path.join("HEAD").is_file()).then_some(bare_cfg)
}

pub fn read_primary_remote_url(repo_path: &Path) -> Option<String> {
    const MAX_CONFIG_BYTES: u64 = 256 * 1024;
    let cfg_path = resolve_git_config_path(repo_path)?;
    let mut contents = String::new();
    File::open(cfg_path).ok()?.take(MAX_CONFIG_BYTES).read_to_string(&mut contents).ok()?;

    let mut current_remote: Option<String> = None;
    let mut origin_url: Option<String> = None;
    let mut first_url: Option<String> = None;

    for raw in contents.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let header = &line[1..line.len() - 1];
            current_remote =
                header.strip_prefix("remote \"").and_then(|rest| rest.strip_suffix('"')).map(ToString::to_string);
            continue;
        }
        if current_remote.is_some()
            && let Some((key, val)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("url")
        {
            let url = val.trim().trim_matches('"').to_string();
            if url.is_empty() {
                continue;
            }
            if current_remote.as_deref() == Some("origin") {
                origin_url = Some(url);
                break;
            }
            if first_url.is_none() {
                first_url = Some(url);
            }
        }
    }

    origin_url.or(first_url)
}
