//! Lightweight, zero-dependency $O(N)$ syntax tokenizer for diff and blame views.
//! Covers Rust, JS/TS, Python, Go, C/C++/C#/Java/Kotlin/Swift, JSON, TOML, YAML,
//! HTML/XML, CSS, SQL, Shell, PowerShell, and Markdown with strict line-length
//! guards so minified files never consume CPU.

mod keywords;
mod tokenizer;

pub use tokenizer::highlight_line;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxTokenKind {
    Plain,
    Keyword,
    TypeName,
    StringLit,
    Comment,
    Number,
    Attribute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LangKind {
    Rust,
    JsTs,
    Python,
    Go,
    CFamily,
    Shell,
    Sql,
    Data, // JSON / TOML / YAML
    Markup,
    Css,
    Markdown,
    Plain,
}

/// Returns `true` when `path` refers to a raster image format previewable inline.
pub fn is_image_path(path: &str) -> bool {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico"
    )
}

pub(super) fn detect_lang(path: &str) -> LangKind {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => LangKind::Rust,
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" => LangKind::JsTs,
        "py" | "pyw" | "pyi" => LangKind::Python,
        "go" => LangKind::Go,
        "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "cs" | "java" | "kt" | "kts" | "swift"
        | "zig" | "dart" => LangKind::CFamily,
        "sh" | "bash" | "zsh" | "ps1" | "psm1" | "bat" | "cmd" => LangKind::Shell,
        "sql" => LangKind::Sql,
        "json" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "properties" => LangKind::Data,
        "html" | "htm" | "xml" | "svg" | "xaml" | "csproj" | "plist" => LangKind::Markup,
        "css" | "scss" | "less" => LangKind::Css,
        "md" | "markdown" => LangKind::Markdown,
        _ => LangKind::Plain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_keywords_types_strings_numbers_and_comments() {
        let toks = highlight_line(
            "src/main.rs",
            "pub fn demo(x: String) { let n = 42; println!(\"hi\"); // ok }",
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::Keyword && t == "pub")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::Keyword && t == "fn")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::TypeName && t == "String")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::Number && t == "42")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::Attribute && t == "println!")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::StringLit && t == "\"hi\"")
        );
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::Comment && t.contains("// ok"))
        );
    }

    #[test]
    fn guards_long_minified_lines_and_detects_images() {
        let huge = "a".repeat(2000);
        let toks = highlight_line("bundle.min.js", &huge);
        assert_eq!(toks.len(), 1);
        assert_eq!(toks[0].0, SyntaxTokenKind::Plain);

        assert!(is_image_path("images/1.png"));
        assert!(is_image_path("assets/photo.JPG"));
        assert!(!is_image_path("src/main.rs"));
    }

    #[test]
    fn escapes_multibyte_utf8_in_strings_without_panicking() {
        let toks = highlight_line("src/lib.rs", "let s = \"\\ü\\ş\\ğ\";");
        assert!(
            toks.iter()
                .any(|(k, t)| *k == SyntaxTokenKind::StringLit && t == "\"\\ü\\ş\\ğ\"")
        );
    }
}
