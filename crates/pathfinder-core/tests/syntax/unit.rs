use pathfinder_core::{SyntaxTokenKind, highlight_line, is_image_path};
use pretty_assertions::assert_eq;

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
