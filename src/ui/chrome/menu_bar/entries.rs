use super::MenuEntry;
use super::{
    menu_branch, menu_edit, menu_local, menu_query_tools, menu_remote, menu_repo, menu_review, menu_view,
    menu_window_help,
};
use crate::foundation::platform;
use crate::state::{PathFinderApp, TopMenu};

pub(in crate::ui::chrome) fn build_menu_entries(app: &PathFinderApp, menu: TopMenu) -> Vec<MenuEntry> {
    let mod_key = platform::primary_modifier_label();
    let mut entries = match menu {
        TopMenu::Repository => menu_repo::build_repository_menu(app, mod_key),
        TopMenu::Edit => menu_edit::build_edit_menu(app, mod_key),
        TopMenu::View => menu_view::build_view_menu(app, mod_key),
        TopMenu::Remote => menu_remote::build_remote_menu(app, mod_key),
        TopMenu::Local => menu_local::build_local_menu(app, mod_key),
        TopMenu::Branch => menu_branch::build_branch_menu(app, mod_key),
        TopMenu::Query => menu_query_tools::build_query_menu(app, mod_key),
        TopMenu::Tools => menu_query_tools::build_tools_menu(app),
        TopMenu::Review => menu_review::build_review_menu(app),
        TopMenu::Window => menu_window_help::build_window_menu(app, mod_key),
        TopMenu::Help => menu_window_help::build_help_menu(app, mod_key),
    };
    if !app.settings.custom_shortcuts.is_empty() {
        apply_bindings(&mut entries, app);
    }
    entries
}
fn apply_bindings(entries: &mut [MenuEntry], app: &PathFinderApp) {
    for entry in entries {
        match entry {
            MenuEntry::Item { id, shortcut, .. } => {
                if let Some(key) = super::super::shortcut_ids::command_id(id)
                    .and_then(|name| app.settings.custom_shortcuts.get(name))
                {
                    shortcut.clone_from(key);
                }
            }
            MenuEntry::Submenu { children, .. } => apply_bindings(children, app),
            MenuEntry::Separator => {}
        }
    }
}
