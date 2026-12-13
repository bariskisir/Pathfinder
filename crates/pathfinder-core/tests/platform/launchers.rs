use pathfinder_core::open_url;
use pretty_assertions::assert_eq;

#[test]
fn open_url_rejects_unsafe_schemes_and_control_characters_before_spawning() {
    for url in [
        "file:///etc/passwd",
        "ftp://example.com/archive.zip",
        "javascript:alert(1)",
        "mailto:someone@example.com",
        "",
    ] {
        let error = open_url(url).expect_err("unsafe URL must be rejected");
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::InvalidInput,
            "url `{url}`"
        );
    }

    let embedded_newline = "https://example.com/path\nmalicious";
    let error = open_url(embedded_newline).expect_err("control characters must be rejected");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}
