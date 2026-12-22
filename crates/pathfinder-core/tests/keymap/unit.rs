use pathfinder_core::{PlatformKind, ShortcutRegistry};
use pretty_assertions::assert_eq;
use std::collections::HashSet;

#[test]
fn shortcut_ids_and_keystrokes_are_unique() {
    let all = ShortcutRegistry::all();
    assert!(
        all.len() >= 180,
        "expected comprehensive shortcut catalog, got {}",
        all.len()
    );
    let mut ids = HashSet::new();
    let mut scoped_keys = HashSet::new();
    for s in &all {
        assert!(ids.insert(s.id), "duplicate shortcut id: {}", s.id);
        assert!(!s.label.is_empty(), "empty shortcut label for {}", s.id);
        if !s.gpui_keystroke.is_empty() {
            assert!(
                scoped_keys.insert((s.category.scope(), s.gpui_keystroke)),
                "duplicate keystroke `{}` in scope {:?} (id={})",
                s.gpui_keystroke,
                s.category.scope(),
                s.id
            );
        }
    }
}

#[test]
fn platform_formatting_uses_cmd_on_macos_and_ctrl_on_win_linux() {
    let commit = ShortcutRegistry::by_id("local.commit").unwrap();
    assert_eq!(commit.display_for_platform(PlatformKind::Windows), "Ctrl+K");
    assert_eq!(commit.display_for_platform(PlatformKind::Linux), "Ctrl+K");
    assert_eq!(commit.display_for_platform(PlatformKind::MacOs), "⌘K");

    assert_eq!(
        ShortcutRegistry::by_id("local.remove")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Ctrl+-"
    );
    assert_eq!(
        ShortcutRegistry::by_id("edit.copy_path")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Alt+Insert"
    );
    assert_eq!(
        ShortcutRegistry::by_id("repo.add_group")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        ""
    );

    assert_eq!(
        ShortcutRegistry::by_id("nav.up")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "↑"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.down")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "↓"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.activate")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Enter"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.page_up")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "PgUp"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.page_down")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "PgDn"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.home")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Home"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.end")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "End"
    );
    assert_eq!(
        ShortcutRegistry::by_id("files.select_all")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Ctrl+A"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.extend_up")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Shift+↑"
    );
    assert_eq!(
        ShortcutRegistry::by_id("nav.extend_down")
            .unwrap()
            .display_for_platform(PlatformKind::Windows),
        "Shift+↓"
    );
}
