use super::context_menu::{CtxEntry, build_context_entries};
use super::menu_bar::{MenuEntry, build_menu_entries};
use crate::state::{PathFinderApp, TopMenu};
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
    let mut parts = label.trim_start_matches('⌘').split('+').filter(|p| !p.is_empty());
    let Some(name) = parts.next_back() else {
        return false;
    };
    let mut control = false;
    let mut platform = label.starts_with('⌘');
    let mut alt = false;
    let mut shift = false;
    for part in parts {
        match part {
            "Ctrl" => control = true,
            "Cmd" => platform = true,
            "Shift" => shift = true,
            "Alt" => alt = true,
            _ => return false,
        }
    }
    let m = key.modifiers;
    m.control == control
        && m.platform == platform
        && m.alt == alt
        && m.shift == shift
        && name.eq_ignore_ascii_case(&key.key)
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

fn menu_command(entries: Vec<MenuEntry>, key: &Keystroke) -> Option<Command> {
    entries.into_iter().find_map(|entry| match entry {
        MenuEntry::Item { shortcut, enabled, action, .. } if matches_shortcut(&shortcut, key) => {
            Some(command(enabled, action))
        }
        MenuEntry::Submenu { children, .. } => menu_command(children, key),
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
    if let Some(menu) = app.open_menu
        && let Some(action) = menu_command(build_menu_entries(app, menu), key)
    {
        return Some(action);
    }
    if key.key == "f2" {
        return None;
    }
    TopMenu::ALL.into_iter().find_map(|menu| menu_command(build_menu_entries(app, menu), key))
}

pub(crate) fn subscribe(cx: &mut Context<PathFinderApp>) -> Subscription {
    let owner = cx.entity().downgrade();
    cx.intercept_keystrokes(move |event, window, cx| {
        let key = &event.keystroke;
        let mods = key.modifiers;
        if !(mods.control
            || mods.platform
            || mods.alt
            || key.key.strip_prefix('f').is_some_and(|n| n.parse::<u8>().is_ok()))
        {
            return;
        }
        if event
            .context_stack
            .iter()
            .any(|c| c.contains("Input") || c.contains("Textarea") || c.contains("PathfinderModal"))
        {
            return;
        }
        let _ = owner.update(cx, |app, cx| {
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
