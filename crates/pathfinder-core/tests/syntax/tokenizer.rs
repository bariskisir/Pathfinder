use pathfinder_core::SyntaxTokenKind;
use pathfinder_core::highlight_line;
use pretty_assertions::assert_eq;

#[test]
fn tokens_reconstruct_every_original_line_losslessly() {
    let cases = [
        (
            "src/main.rs",
            "pub fn main() { let value = \"ok\"; } // done",
        ),
        ("web/app.ts", "const answer: number = 42; // note"),
        ("scripts/run.py", "def run(value): return value  # comment"),
        (
            "db/schema.sql",
            "SELECT * FROM users WHERE id = 7; -- active",
        ),
        (
            "web/index.html",
            "<section class=\"hero\">Pathfinder</section>",
        ),
        ("data/settings.json", "\"telemetry_enabled\": true,"),
        ("docs/guide.md", "# Heading"),
        ("README", "plain text stays plain"),
    ];

    for (path, line) in cases {
        let rendered: String = highlight_line(path, line)
            .into_iter()
            .map(|(_, text)| text)
            .collect();

        assert_eq!(rendered, line, "path `{path}`");
    }
}

#[test]
fn language_specific_markers_are_classified() {
    assert_eq!(
        highlight_line("script.py", "# comment"),
        vec![(SyntaxTokenKind::Comment, "# comment".to_string())]
    );
    assert_eq!(
        highlight_line("query.sql", "-- comment"),
        vec![(SyntaxTokenKind::Comment, "-- comment".to_string())]
    );
    assert_eq!(
        highlight_line("index.html", "<section>"),
        vec![
            (SyntaxTokenKind::Keyword, "<section".to_string()),
            (SyntaxTokenKind::Plain, ">".to_string()),
        ]
    );
    assert_eq!(
        highlight_line("guide.md", "# Title"),
        vec![(SyntaxTokenKind::Keyword, "# Title".to_string())]
    );
    assert_eq!(
        highlight_line("guide.md", "> quote"),
        vec![(SyntaxTokenKind::Comment, "> quote".to_string())]
    );
    assert_eq!(
        highlight_line("guide.md", "```rust"),
        vec![(SyntaxTokenKind::Attribute, "```rust".to_string())]
    );
}

#[test]
fn overlong_and_unknown_lines_stay_single_plain_token() {
    let long = format!("let value = \"{}\";", "x".repeat(600));
    assert_eq!(
        highlight_line("src/main.rs", &long),
        vec![(SyntaxTokenKind::Plain, long.clone())]
    );

    assert_eq!(
        highlight_line("LICENSE", "some plain text"),
        vec![(SyntaxTokenKind::Plain, "some plain text".to_string())]
    );
}
