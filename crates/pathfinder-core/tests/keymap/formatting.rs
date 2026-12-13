use pathfinder_core::ActionCategory;
use pathfinder_core::KeyShortcut;
use pathfinder_core::PlatformKind;
use pretty_assertions::assert_eq;

fn shortcut(gpui_keystroke: &'static str) -> KeyShortcut {
    KeyShortcut {
        id: "test.shortcut",
        category: ActionCategory::Repository,
        label: "Test Shortcut",
        gpui_keystroke,
    }
}

#[test]
fn formatting_maps_special_keys_and_literal_hyphen() {
    for (keystroke, expected) in [
        ("up", "↑"),
        ("down", "↓"),
        ("pageup", "PgUp"),
        ("pagedown", "PgDn"),
        ("home", "Home"),
        ("end", "End"),
        ("insert", "Insert"),
        ("delete", "Delete"),
        ("backspace", "Backspace"),
        ("tab", "Tab"),
        ("escape", "Esc"),
        ("enter", "Enter"),
        ("return", "Enter"),
        ("secondary--", "Ctrl+-"),
        ("f5", "F5"),
    ] {
        assert_eq!(
            shortcut(keystroke).display_for_platform(PlatformKind::Windows),
            expected,
            "keystroke `{keystroke}`"
        );
    }
}

#[test]
fn macos_uses_native_modifier_glyphs_and_unassigned_is_empty() {
    assert_eq!(
        shortcut("secondary-shift-alt-left").display_for_platform(PlatformKind::MacOs),
        "⌘⇧⌥←"
    );
    assert_eq!(
        shortcut("secondary-k").display_for_platform(PlatformKind::MacOs),
        "⌘K"
    );
    assert_eq!(shortcut("").display_for_platform(PlatformKind::MacOs), "");
    assert_eq!(shortcut("").display_for_platform(PlatformKind::Windows), "");
}
