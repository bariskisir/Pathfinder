use super::*;
use std::collections::HashSet;

#[test]
fn shortcut_ids_and_keystrokes_are_unique() {
    let all = ShortcutRegistry::all();
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    for s in &all {
        assert!(ids.insert(s.id), "duplicate shortcut id: {}", s.id);
        assert!(
            keys.insert(s.gpui_keystroke),
            "duplicate keystroke: {}",
            s.gpui_keystroke
        );
    }
}

#[test]
fn platform_formatting_uses_cmd_on_macos_and_ctrl_on_win_linux() {
    let commit = ShortcutRegistry::by_id("local.commit").unwrap();
    assert_eq!(commit.display_for_platform(PlatformKind::Windows), "Ctrl+K");
    assert_eq!(commit.display_for_platform(PlatformKind::Linux), "Ctrl+K");
    assert_eq!(commit.display_for_platform(PlatformKind::MacOs), "⌘K");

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
