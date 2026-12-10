//! Clic con el menú del icono abierto.

use dokka_components::menu_panel::menu_row_at;

use crate::Menubar;

use super::click::MenubarClick;
use super::click_hit::{in_clock, in_icon};

impl Menubar {
    pub(crate) fn click_over_menu(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> MenubarClick {
        if let Some(menu) = self.menu.as_ref()
            && let Some(index) = menu_row_at(&menu.rows, menu.panel, x, y)
        {
            let action = menu.actions[index];
            if let Some(action) = action {
                self.menu = None;
                self.icon_hovered = in_icon(x, y, &self.icon_hit());
                self.clock_hovered = in_clock(x, y, &self.clock_hit(bar_width));
                return MenubarClick::Chosen(action);
            }
            return MenubarClick::Dismissed;
        }
        // La hora cambia al calendario y la fila a su panel, sin cerrar.
        if in_clock(x, y, &self.clock_hit(bar_width)) {
            self.menu = None;
            self.open_calendar();
            return MenubarClick::CalendarOpened;
        }
        if let Some(kind) = self.tray_kind_at(bar_width, x, y) {
            self.menu = None;
            self.open_tray(kind, bar_width, screen_height);
            return MenubarClick::TrayOpened;
        }
        if in_icon(x, y, &self.icon_hit()) {
            self.menu = None;
            self.icon_hovered = true;
            return MenubarClick::Dismissed;
        }
        self.menu = None;
        self.icon_hovered = false;
        self.clock_hovered = false;
        MenubarClick::Dismissed
    }
}
