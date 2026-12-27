mod shortcut_ids;
pub(crate) use shortcut_ids::configurable_shortcuts;
mod shortcuts;
pub(crate) use shortcuts::subscribe;
mod banners;
mod context_menu;
mod menu_bar;
mod status_bar;
mod toolbar;
mod window_frame;

pub use banners::{
    render_action_banner, render_bottom_notification_bar, render_reserved_bottom_notification_slot,
};
pub use context_menu::render_context_menu;
pub(crate) fn shortcut_labels(
    app: &crate::state::PathFinderApp,
) -> std::collections::HashMap<&'static str, String> {
    use menu_bar::MenuEntry;
    let mut entries: Vec<_> =
        crate::state::TopMenu::ALL.into_iter().flat_map(|menu| menu_bar::build_menu_entries(app, menu)).collect();
    let mut labels = std::collections::HashMap::new();
    while let Some(entry) = entries.pop() {
        match entry {
            MenuEntry::Item { id, label, .. } => {
                if let Some(command) = shortcut_ids::command_id(&id) {
                    labels.insert(command, label.trim_start_matches(['✓', ' ']).to_owned());
                }
            }
            MenuEntry::Submenu { children, .. } => entries.extend(children),
            MenuEntry::Separator => {}
        }
    }
    labels
}
pub use menu_bar::render_menu_bar;
pub use status_bar::render_status_bar;
pub use toolbar::render_toolbar;
pub use window_frame::build_os_window_options;
pub(crate) use window_frame::render_csd_titlebar;
