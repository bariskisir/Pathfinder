use crate::state::{ContextMenuState, ContextMenuTarget, PathFinderApp, ToolbarDropdown, TopMenu};
use gpui_kit::{Context, Pixels, Point};

impl PathFinderApp {
    pub(in crate::state) fn dismiss_popups(&mut self) {
        self.open_menu = None;
        self.open_submenu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;
        self.context_menu_submenu = None;
        self.open_toolbar_dropdown = None;
        self.files_view_menu_open = false;
        self.journal_view_menu_open = false;
        self.changes_menu_open = false;
        self.changes_lang_picker_open = false;
    }

    pub fn set_open_menu(&mut self, menu: Option<TopMenu>, cx: &mut Context<Self>) {
        if self.open_menu != menu {
            if menu.is_some() {
                self.dismiss_popups();
            }
            self.open_menu = menu;
            self.menu_scroll_offset = 0;
            self.open_submenu = None;
            cx.notify();
        }
    }

    pub fn set_open_toolbar_dropdown(&mut self, dropdown: Option<ToolbarDropdown>, cx: &mut Context<Self>) {
        if dropdown.is_some() {
            self.dismiss_popups();
        }
        self.open_toolbar_dropdown = dropdown;
        cx.notify();
    }

    pub fn set_changes_menu_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if open {
            self.dismiss_popups();
        }
        self.changes_menu_open = open;
        cx.notify();
    }

    pub fn open_context_menu(
        &mut self,
        target: ContextMenuTarget,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_popups();
        self.context_menu = Some(ContextMenuState { target, position });
        cx.notify();
    }

    pub fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu.is_some() {
            self.context_menu = None;
            self.context_menu_scroll_offset = 0;
            self.context_menu_submenu = None;
            cx.notify();
        }
    }
}
