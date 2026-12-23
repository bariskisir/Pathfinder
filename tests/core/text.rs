use crate::foundation::truncate_chars;
use pretty_assertions::assert_eq;

#[test]
fn truncate_chars_respects_multibyte_utf8_boundaries() {
    assert_eq!(truncate_chars("abcdef012345", 7), "abcdef0");
    assert_eq!(truncate_chars("short", 10), "short");
    assert_eq!(truncate_chars("feature/çözüm-özellik", 10), "feature/çö");
    assert_eq!(truncate_chars("日本語ブランチ", 3), "日本語");
    assert_eq!(truncate_chars("🚀✨🔥", 2), "🚀✨");
}
