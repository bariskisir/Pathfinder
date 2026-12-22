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
