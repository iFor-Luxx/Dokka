//! Clic con la fila abierta: reparte al panel real o cierra.

use crate::Menubar;

use super::click::MenubarClick;
use super::click_hit::{in_clock, in_icon};

impl Menubar {
    pub(crate) fn click_inner(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> MenubarClick {
        if let Some(click) = self.update_click(x, y, bar_width) {
            return click;
        }
        if self.menu.is_some() {
            return self.click_over_menu(x, y, bar_width, screen_height);
        }
        if self.calendar.is_some() {
            return self.click_over_calendar(x, y, bar_width, screen_height);
        }
        if self.tray.is_some() {
            return self.click_over_tray(x, y, bar_width, screen_height);
        }
        if in_icon(x, y, &self.icon_hit()) {
            self.open_at(bar_width);
            return MenubarClick::MenuOpened;
        }
        if in_clock(x, y, &self.clock_hit(bar_width)) {
            self.open_calendar();
            return MenubarClick::CalendarOpened;
        }
        if let Some(kind) = self.tray_kind_at(bar_width, x, y) {
            self.open_tray(kind, bar_width, screen_height);
            return MenubarClick::TrayOpened;
        }
        MenubarClick::Dismissed
    }

    fn click_over_tray(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> MenubarClick {
        if let Some(click) = self.gallery_press(x, y, bar_width, screen_height) {
            return click;
        }
        if let Some(click) = self.control_closing_click(x, y, bar_width) {
            return click;
        }
        // Con el menú de salidas abierto, el clic es suyo aunque caiga fuera
        // del panel: elige o cierra sin tocar la fila.
        if let Some(click) = self.click_volume_menu(x, y, bar_width, screen_height) {
            return click;
        }
        // Dentro del panel real: su propio golpe decide (o no cierra).
        if self.tray_contains(x, y)
            && let Some(kind) = self.tray_kind()
        {
            let chosen = match kind {
                super::TrayKind::Battery => self.battery_click(x, y),
                super::TrayKind::Volume => self.volume_click(x, y, bar_width, screen_height),
                super::TrayKind::Network => self.network_click(x, y),
                super::TrayKind::Music => self.music_click(x, y),
                super::TrayKind::Background => self.background_click(x, y),
                super::TrayKind::Language => self.language_click(x, y),
                super::TrayKind::Search => self.search_click(x, y),
                super::TrayKind::ControlCenter => self.control_click(x, y, bar_width),
            };
            if let Some(action) = chosen {
                return MenubarClick::Chosen(action);
            }
            // La tarjeta de red del centro abre el panel de red.
            if self.tray_kind() != Some(kind) {
                return MenubarClick::TrayOpened;
            }
            return MenubarClick::TrayKept;
        }
        if self.search_margin_contains(x, y) {
            return MenubarClick::TrayKept;
        }
        self.click_tray_tail(x, y, bar_width, screen_height)
    }
}
