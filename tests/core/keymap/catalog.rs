use crate::foundation::ShortcutRegistry;
use pretty_assertions::assert_eq;

#[test]
fn registry_lookup_returns_the_canonical_entry() {
    let all = ShortcutRegistry::all();
    assert!(all.len() >= 180);

    let commit = ShortcutRegistry::by_id("local.commit").expect("local.commit must exist");

    assert_eq!(commit.id, "local.commit");
    assert!(!commit.label.is_empty());
    assert!(!commit.gpui_keystroke.is_empty());
    assert!(all.iter().any(|entry| entry.id == commit.id));
    assert!(ShortcutRegistry::by_id("does.not.exist").is_none());
}
