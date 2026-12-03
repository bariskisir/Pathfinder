use super::keywords::is_keyword;
use super::{LangKind, SyntaxTokenKind, detect_lang};

const MAX_HIGHLIGHT_BYTES: usize = 512;

/// Tokenizes a single source line into contiguous `(SyntaxTokenKind, String)` runs.
pub fn highlight_line(path: &str, line: &str) -> Vec<(SyntaxTokenKind, String)> {
    let lang = detect_lang(path);
    if lang == LangKind::Plain || line.is_empty() || line.len() > MAX_HIGHLIGHT_BYTES {
        return vec![(SyntaxTokenKind::Plain, line.to_string())];
    }

    if lang == LangKind::Markdown {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            return vec![(SyntaxTokenKind::Keyword, line.to_string())];
        }
        if trimmed.starts_with("```") {
            return vec![(SyntaxTokenKind::Attribute, line.to_string())];
        }
        if trimmed.starts_with('>') {
            return vec![(SyntaxTokenKind::Comment, line.to_string())];
        }
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut out: Vec<(SyntaxTokenKind, String)> = Vec::new();
    let mut i = 0usize;

    let push_tok = |out: &mut Vec<(SyntaxTokenKind, String)>, kind: SyntaxTokenKind, text: &str| {
        if text.is_empty() {
            return;
        }
        if let Some((last_k, last_s)) = out.last_mut()
            && *last_k == kind
        {
            last_s.push_str(text);
            return;
        }
        out.push((kind, text.to_string()));
    };

    while i < len {
        let b = bytes[i];

        // Line comments: //, #, --
        if b == b'/'
            && i + 1 < len
            && bytes[i + 1] == b'/'
            && matches!(
                lang,
                LangKind::Rust | LangKind::JsTs | LangKind::Go | LangKind::CFamily | LangKind::Css
            )
        {
            push_tok(&mut out, SyntaxTokenKind::Comment, &line[i..]);
            break;
        }
        if b == b'#' && matches!(lang, LangKind::Python | LangKind::Shell | LangKind::Data) {
            push_tok(&mut out, SyntaxTokenKind::Comment, &line[i..]);
            break;
        }
        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' && lang == LangKind::Sql {
            push_tok(&mut out, SyntaxTokenKind::Comment, &line[i..]);
            break;
        }

        // Rust attributes / C preprocessor / decorators
        if (b == b'#'
            && lang == LangKind::Rust
            && i + 1 < len
            && (bytes[i + 1] == b'[' || bytes[i + 1] == b'!'))
            || (b == b'@' && matches!(lang, LangKind::Python | LangKind::JsTs | LangKind::CFamily))
        {
            let start = i;
            i += 1;
            while i < len && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            push_tok(&mut out, SyntaxTokenKind::Attribute, &line[start..i]);
            continue;
        }

        // Markup tags <tag> / </tag>
        if b == b'<' && lang == LangKind::Markup {
            let start = i;
            i += 1;
            if i < len && bytes[i] == b'/' {
                i += 1;
            }
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_tok(&mut out, SyntaxTokenKind::Keyword, &line[start..i]);
            continue;
        }

        // Strings ("...", '...', `...`)
        if b == b'"'
            || (b == b'\'' && lang != LangKind::Rust)
            || (b == b'`' && lang == LangKind::JsTs)
        {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    let esc_len = line[i + 1..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(1);
                    i += 1 + esc_len;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += line[i..].chars().next().map(char::len_utf8).unwrap_or(1);
            }
            push_tok(&mut out, SyntaxTokenKind::StringLit, &line[start..i]);
            continue;
        }

        // Numbers
        if b.is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_tok(&mut out, SyntaxTokenKind::Number, &line[start..i]);
            continue;
        }

        // Identifiers / Keywords / Types
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let kind = if is_keyword(lang, word) {
                SyntaxTokenKind::Keyword
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && word.chars().any(|c| c.is_ascii_lowercase())
            {
                SyntaxTokenKind::TypeName
            } else if lang == LangKind::Rust && i < len && bytes[i] == b'!' {
                i += 1;
                SyntaxTokenKind::Attribute
            } else {
                SyntaxTokenKind::Plain
            };
            push_tok(&mut out, kind, &line[start..i]);
            continue;
        }

        // Advance cleanly by one UTF-8 char
        let ch_len = line[i..].chars().next().map(char::len_utf8).unwrap_or(1);
        push_tok(&mut out, SyntaxTokenKind::Plain, &line[i..i + ch_len]);
        i += ch_len;
    }

    out
}
