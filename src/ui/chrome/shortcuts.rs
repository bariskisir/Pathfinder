use super::context_menu::{CtxEntry, build_context_entries};
use super::menu_bar::{MenuEntry, build_menu_entries};
use super::shortcut_ids::{bound_action, command_id};
use crate::foundation::ShortcutRegistry;
use crate::state::{ActiveModal, PathFinderApp, TopMenu};
use crate::ui::widgets::AppActionFn;
use gpui_kit::{Context, Keystroke, Subscription};

enum Command {
    Disabled,
    Run(AppActionFn),
}

fn command(enabled: bool, action: AppActionFn) -> Command {
    if enabled { Command::Run(action) } else { Command::Disabled }
}

pub(crate) fn matches_shortcut(label: &str, key: &Keystroke) -> bool {
    if label.is_empty() {
        return false;
    }
    let normalized = label.trim().replace('⌘', "Cmd+").replace('⌥', "Alt+").replace('⇧', "Shift+");
    let mut parts = normalized.split('+').map(str::trim).filter(|p| !p.is_empty());
    let Some(name) = parts.next_back() else {
        return false;
    };
    let mut control = false;
    let mut platform = false;
    let mut alt = false;
    let mut shift = false;
    for part in parts {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => control = true,
            "cmd" | "command" => platform = true,
            "shift" => shift = true,
            "alt" | "option" => alt = true,
            _ => return false,
        }
    }
    let m = key.modifiers;
    m.control == control
        && m.platform == platform
        && m.alt == alt
        && m.shift == shift
        && match name.to_ascii_lowercase().as_str() {
            "page up" | "pgup" => key.key == "pageup",
            "page down" | "pgdn" => key.key == "pagedown",
            _ => name.eq_ignore_ascii_case(&key.key),
        }
}

fn context_command(entries: Vec<CtxEntry>, key: &Keystroke) -> Option<Command> {
    entries.into_iter().find_map(|entry| match entry {
        CtxEntry::Item { shortcut, enabled, action, .. } if matches_shortcut(&shortcut, key) => {
            Some(command(enabled, action))
        }
        CtxEntry::Submenu { items, .. } => context_command(items, key),
        _ => None,
    })
}

fn menu_command(entries: Vec<MenuEntry>, key: &Keystroke, custom: Option<&str>) -> Option<Command> {
    entries.into_iter().find_map(|entry| match entry {
        MenuEntry::Item { id, shortcut, enabled, action, .. }
            if matches_shortcut(&shortcut, key) && custom.is_none_or(|name| command_id(&id) == Some(name)) =>
        {
            Some(command(enabled, action))
        }
        MenuEntry::Submenu { children, .. } => menu_command(children, key, custom),
        _ => None,
    })
}

fn resolve(app: &PathFinderApp, key: &Keystroke) -> Option<Command> {
    if let Some(menu) = &app.context_menu
        && let Some(action) = context_command(build_context_entries(app, menu.target.clone()), key)
    {
        return Some(action);
    }
    if app.has_blocking_main_modal() {
        return None;
    }
    let bindings = &app.settings.custom_shortcuts;
    for (id, label) in bindings {
        if matches_shortcut(label, key) {
            if let Some(cmd) = TopMenu::ALL
                .into_iter()
                .find_map(|menu| menu_command(build_menu_entries(app, menu), key, Some(id)))
            {
                return Some(cmd);
            }
            if let Some(action) = bound_action(id) {
                return Some(Command::Run(Box::new(move |_, window, cx| {
                    window.dispatch_action(action.boxed_clone(), cx)
                })));
            }
        }
    }
    let rebound = || {
        !bindings.is_empty()
            && ShortcutRegistry::all()
                .iter()
                .any(|sc| bindings.contains_key(sc.id) && matches_shortcut(&sc.display(), key))
    };
    if let Some(menu) = app.open_menu
        && let Some(action) = menu_command(build_menu_entries(app, menu), key, None)
    {
        return Some(action);
    }
    if key.key == "f2" {
        return rebound().then_some(Command::Disabled);
    }
    TopMenu::ALL
        .into_iter()
        .find_map(|menu| menu_command(build_menu_entries(app, menu), key, None))
        .or_else(|| rebound().then_some(Command::Disabled))
}

pub(crate) fn subscribe(cx: &mut Context<PathFinderApp>) -> Subscription {
    let owner = cx.entity().downgrade();
    cx.intercept_keystrokes(move |event, window, cx| {
        let key = &event.keystroke;
        let mods = key.modifiers;
        let shortcut_key = mods.control
            || mods.platform
            || mods.alt
            || key.key.strip_prefix('f').is_some_and(|n| n.parse::<u8>().is_ok());
        if event.context_stack.iter().any(|c| c.contains("PathfinderModal")) {
            let plain_home_end = !mods.control
                && !mods.platform
                && !mods.alt
                && !mods.shift
                && matches!(key.key.as_str(), "home" | "end");
            if plain_home_end {
                let mut handled = false;
                let _ = owner.update(cx, |app, cx| {
                    let empty = match &app.modal {
                        ActiveModal::Integration(_) => app.revision_filter.read(cx).value().is_empty(),
                        ActiveModal::CommandPalette | ActiveModal::FindObject { .. } => {
                            app.modal_input_1.read(cx).value().is_empty()
                        }
                        _ => false,
                    };
                    if empty {
                        handled =
                            app.navigate_revisions(&key.key, cx) || app.navigate_quick_find(&key.key, window, cx);
                    }
                });
                if handled {
                    cx.stop_propagation();
                }
            }
            return;
        }
        if event.context_stack.iter().any(|c| c.contains("Input") || c.contains("Textarea")) {
            return;
        }
        let _ = owner.update(cx, |app, cx| {
            if !shortcut_key
                && (app.settings.custom_shortcuts.is_empty()
                    || !(app.settings.custom_shortcuts.values().any(|label| matches_shortcut(label, key))
                        || matches!(
                            key.key.as_str(),
                            "up" | "down" | "pageup" | "pagedown" | "home" | "end" | "enter" | "delete"
                        )))
            {
                return;
            }
            let windows = &app.detail_windows;
            if ![windows.main_window, windows.special_view.handle, windows.inspector.handle]
                .into_iter()
                .flatten()
                .any(|handle| handle.window_id() == window.window_handle().window_id())
            {
                return;
            }
            if let Some(command) = resolve(app, key) {
                cx.stop_propagation();
                if let Command::Run(action) = command {
                    app.close_context_menu(cx);
                    app.set_open_menu(None, cx);
                    action(app, window, cx);
                }
            }
        });
    })
}
