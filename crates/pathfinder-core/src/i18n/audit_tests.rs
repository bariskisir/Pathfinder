use super::catalog_tests::workspace_locales_dir;
use super::*;
use std::collections::BTreeSet;
use std::path::Path;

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
fn all_locales_have_placeholder_parity_native_git_terms_and_zero_forbidden_strings() {
    let dir = workspace_locales_dir();
    let source = FilesystemLocaleSource::from_dir(dir);
    let en = source.load_strings("en").expect("en.json must parse");

    let forbidden_substrings = [
        concat!("smart", "git"),
        concat!("smart", "-git"),
        concat!("smart ", "git"),
        concat!("syn", "tevo"),
        concat!("vs", "code"),
        concat!("vs ", "code"),
        concat!("visual ", "studio"),
        concat!("dark ", "modern"),
        concat!("light ", "modern"),
        concat!("no ", "telemetry"),
        concat!("no ", "license"),
        concat!("telemetri ", "yok"),
        concat!("lisans ", "yok"),
        concat!("ücret", "siz"),
    ];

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
            let lower = val.to_lowercase();
            for bad in forbidden_substrings {
                assert!(
                    !lower.contains(bad),
                    "forbidden string `{bad}` found in {}.json key `{key}` = `{val}`",
                    locale.code
                );
            }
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

        // Ensure core toolbar & perspective labels are genuinely translated in non-English locales.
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
    let patterns = [".t(\"", ".tf(\"", ".t_fmt(\""];
    for file in files {
        let content = std::fs::read_to_string(&file).unwrap();
        for pat in patterns {
            let mut rest = content.as_str();
            while let Some(idx) = rest.find(pat) {
                let after = &rest[idx + pat.len()..];
                if let Some(end) = after.find('"') {
                    let key = &after[..end];
                    if key.contains('.') && !key.contains('{') && !en.contains_key(key) {
                        missing.push(format!("{}: `{key}`", file.display()));
                    }
                    rest = &after[end + 1..];
                } else {
                    break;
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
