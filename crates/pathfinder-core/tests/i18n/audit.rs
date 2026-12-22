use super::catalog::workspace_locales_dir;
use pathfinder_core::{FilesystemLocaleSource, LocaleInfo, LocaleSource};
use pretty_assertions::assert_eq;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn extract_placeholders(s: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            let mut name = String::new();
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc == '}' {
                    break;
                }
                name.push(nc);
            }
            if !name.is_empty()
                && name
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            {
                out.insert(name);
            }
        }
    }
    out
}

#[test]
fn all_locales_have_placeholder_parity_and_native_git_terms() {
    let dir = workspace_locales_dir();
    let source = FilesystemLocaleSource::from_dir(dir);
    let en = source.load_strings("en").expect("en.json must parse");

    for locale in LocaleInfo::builtin_list() {
        let map = source
            .load_strings(&locale.code)
            .expect("locale must parse");

        for (key, val) in &map {
            assert!(
                !val.contains(concat!("Path", "Finder")),
                "legacy capitalization found in {}.json key `{key}` = `{val}` (expected `Pathfinder`)",
                locale.code
            );
            if let Some(en_val) = en.get(key) {
                let en_ph = extract_placeholders(en_val);
                let loc_ph = extract_placeholders(val);
                assert_eq!(
                    en_ph, loc_ph,
                    "placeholder mismatch in {}.json key `{key}`: en={en_ph:?}, {}={loc_ph:?}",
                    locale.code, locale.code
                );
            }
        }

        if locale.code != "en" {
            for key in [
                "toolbar.pull",
                "toolbar.push",
                "toolbar.fetch",
                "toolbar.stage",
                "toolbar.unstage",
                "perspective.working_tree",
                "perspective.review",
                "perspective.workflow",
                "perspective.log_graph",
                "menu.view",
                "menu.help",
            ] {
                let en_v = en.get(key).unwrap();
                let loc_v = map.get(key).unwrap();
                assert_ne!(
                    loc_v, en_v,
                    "key `{key}` in {}.json is still untranslated English (`{en_v}`)",
                    locale.code
                );
            }
        }
    }
}

#[test]
fn every_i18n_key_used_in_app_sources_exists_in_english_catalog() {
    let dir = workspace_locales_dir();
    let source = FilesystemLocaleSource::from_dir(dir);
    let en = source.load_strings("en").expect("en.json must parse");

    let app_src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("pathfinder-app")
        .join("src");
    assert!(app_src.is_dir(), "expected pathfinder-app/src to exist");

    fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_rs_files(&path, out);
                } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }
    }

    let mut files = Vec::new();
    collect_rs_files(&app_src, &mut files);
    assert!(files.len() > 20, "expected full pathfinder-app source tree");

    let mut missing = Vec::new();
    let fn_names = ["t(\"", "tf(\"", "t_fmt(\""];
    for file in files {
        let content = std::fs::read_to_string(&file).unwrap();
        for (line_no, raw_line) in content.lines().enumerate() {
            let trimmed = raw_line.trim_start();
            if trimmed.starts_with("//") {
                continue;
            }
            let bytes = raw_line.as_bytes();
            for pat in fn_names {
                let mut offset = 0usize;
                while let Some(rel_idx) = raw_line[offset..].find(pat) {
                    let abs_idx = offset + rel_idx;
                    let valid_boundary = abs_idx == 0 || {
                        let prev = bytes[abs_idx - 1];
                        !prev.is_ascii_alphanumeric() && prev != b'_'
                    };
                    let after = &raw_line[abs_idx + pat.len()..];
                    if valid_boundary && let Some(end) = after.find('"') {
                        let key = &after[..end];
                        if key.contains('.')
                            && !key.contains('{')
                            && key.chars().all(|c| {
                                c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'
                            })
                            && !en.contains_key(key)
                        {
                            missing.push(format!("{}:{}: `{key}`", file.display(), line_no + 1));
                        }
                    }
                    offset = abs_idx + pat.len();
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "Found missing i18n keys referenced in pathfinder-app/src:\n{}",
        missing.join("\n")
    );
}
