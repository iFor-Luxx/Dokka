//! Clic con el calendario abierto.

use dokka_components::calendar_panel::calendar_step;

use crate::Menubar;

use super::click::MenubarClick;
use super::click_hit::{contains, in_clock, in_icon};

impl Menubar {
    pub(crate) fn click_over_calendar(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> MenubarClick {
        if let Some(bounds) = self.calendar_bounds(bar_width)
            && let Some(offset) = calendar_step(self.calendar_month_offset(), bounds, x, y)
        {
            if let Some(open) = self.calendar.as_mut() {
                open.month_offset = offset;
            }
            return MenubarClick::CalendarKept;
        }
        // Un clic dentro de la tarjeta (fuera de la píldora) no cierra.
        if let Some(bounds) = self.calendar_bounds(bar_width)
            && contains(bounds, x, y)
        {
            return MenubarClick::CalendarKept;
        }
        // El icono cambia al menú y la fila a su panel, sin cerrar.
        if in_icon(x, y, &self.icon_hit()) {
            self.calendar = None;
            self.nav_hovered = None;
            self.open_at(bar_width);
            return MenubarClick::MenuOpened;
        }
        if let Some(kind) = self.tray_kind_at(bar_width, x, y) {
            self.calendar = None;
            self.nav_hovered = None;
            self.open_tray(kind, bar_width, screen_height);
            return MenubarClick::TrayOpened;
        }
        if in_clock(x, y, &self.clock_hit(bar_width)) {
            self.calendar = None;
            self.nav_hovered = None;
            self.clock_hovered = true;
            return MenubarClick::Dismissed;
        }
        self.calendar = None;
        self.nav_hovered = None;
        self.icon_hovered = false;
        self.clock_hovered = false;
        MenubarClick::Dismissed
    }
}
