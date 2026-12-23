use crate::actions::{CheckForUpdates, CloneRepo, OpenPreferences, OpenRepo, QuitApp, RefreshRepo};
use crate::foundation::APP_NAME;
use gpui_kit::{App, Menu, MenuItem};

pub(super) fn install(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: APP_NAME.into(),
            items: vec![
                MenuItem::action("Preferences...", OpenPreferences),
                MenuItem::action("Check for Updates...", CheckForUpdates),
                MenuItem::separator(),
                MenuItem::action(format!("Quit {APP_NAME}"), QuitApp),
            ],
            disabled: false,
        },
        Menu {
            name: "Repository".into(),
            items: vec![
                MenuItem::action("Open Repository...", OpenRepo),
                MenuItem::action("Clone Repository...", CloneRepo),
                MenuItem::action("Refresh", RefreshRepo),
            ],
            disabled: false,
        },
    ]);
}
