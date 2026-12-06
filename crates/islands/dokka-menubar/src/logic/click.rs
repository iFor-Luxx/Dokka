//! Qué significa un clic: icono, hora, fila, píldora o cerrar fuera.

use super::pointer::hit;
use dokka_components::calendar_panel::calendar_step;
use dokka_components::menu_panel::menu_row_at;

use crate::{Menubar, MenubarAction};

/// Resultado interno del clic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MenubarClick {
    MenuOpened,
    CalendarOpened,
    TrayOpened,
    CalendarKept,
    TrayKept,
    Chosen(MenubarAction),
    Dismissed,
}

impl Menubar {
    /// Decide el clic. Solo uno abierto a la vez: la hora, el icono y cada
    /// icono de la fila cambian directamente de uno a otro; repetir el
    /// mismo lo cierra; fuera o el panel del dock lo cierran.
    /// Soltar tras arrastrar el deslizador no es un clic: el cursor puede haber
    /// quedado sobre el altavoz y silenciaría sin querer.
    pub fn click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
        if let Some((_, original_cells)) = self.control_motion.release()
            && self.shown.control_cells != original_cells
        {
            return Some(MenubarAction::ControlsChanged {
                hidden: self.shown.hidden_controls,
                cells: self.shown.control_cells,
            });
        }
        if std::mem::take(&mut self.dragging_slider) {
            return None;
        }
        let was_hover = std::mem::take(&mut self.hover.by_hover);
        if was_hover && self.tray_kind_at(bar_width, x, y) == self.tray_kind() {
            return None;
        }
        match self.click_inner(x, y, bar_width, screen_height) {
            MenubarClick::Chosen(action) => Some(action),
            MenubarClick::MenuOpened
            | MenubarClick::CalendarOpened
            | MenubarClick::TrayOpened
            | MenubarClick::CalendarKept
            | MenubarClick::TrayKept
            | MenubarClick::Dismissed => None,
        }
    }

    /// Botón abajo: el deslizador fija el nivel ya; lo demás espera al clic.
    pub fn pressed(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        // Un arrastre anterior sin suelta no debe tragarse este clic.
        self.dragging_slider = false;
        self.dragging_brightness = false;
        match self.tray_kind() {
            Some(super::TrayKind::Volume) if self.tray_contains(x, y) => self.volume_press(x, y),
            Some(super::TrayKind::ControlCenter) if self.tray_contains(x, y) => {
                self.control_press(x, y)
            }
            _ => None,
        }
    }

    /// Con el botón abajo (también arrastrando): el nivel sigue al cursor.
    pub fn pointer_moved(&mut self, x: f32, y: f32, bar_width: f32) -> Option<MenubarAction> {
        if self.menu.is_some() {
            self.move_over_menu(x, y, bar_width);
            return None;
        }
        if self.calendar.is_some() {
            self.move_over_calendar(x, y, bar_width);
            return None;
        }
        if self.control_motion.grabbed().is_some() {
            if self.tray_kind() == Some(super::TrayKind::ControlCenter) {
                self.control_reorder(x, y, bar_width);
            }
            return None;
        }
        if self.dragging_slider {
            return match self.tray_kind() {
                Some(super::TrayKind::Volume) => self.volume_drag(x),
                Some(super::TrayKind::ControlCenter) => self.control_drag(x),
                _ => {
                    self.dragging_slider = false;
                    None
                }
            };
        }
        if self.tray.is_some() {
            self.move_over_tray(x, y, bar_width);
            return None;
        }
        self.icon_hovered = hit(x, y, &self.icon_hit());
        self.clock_hovered = hit(x, y, &self.clock_hit(bar_width));
        self.tray_hovered = self.tray_kind_at(bar_width, x, y);
        self.update_hovered = self.update_hit(bar_width, x, y);
        self.update_button_hover(x, y);
        None
    }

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

    fn click_over_menu(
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

    fn click_over_calendar(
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
        // Dentro del panel real: su propio golpe decide (o no cierra).
        if self.tray_contains(x, y)
            && let Some(kind) = self.tray_kind()
        {
            let chosen = match kind {
                super::TrayKind::Battery => None,
                super::TrayKind::Volume => self.volume_click(x, y),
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

    /// `true` si el punto cae en el menú abierto.
    pub fn menu_contains(&self, x: f32, y: f32) -> bool {
        let Some(menu) = &self.menu else {
            return false;
        };
        x >= menu.panel.x
            && x <= menu.panel.x + menu.panel.width
            && y >= menu.panel.y
            && y <= menu.panel.y + menu.panel.height
    }
}

fn in_icon(x: f32, y: f32, bounds: &dokka_scene::Rect) -> bool {
    contains(*bounds, x, y)
}

fn in_clock(x: f32, y: f32, bounds: &dokka_scene::Rect) -> bool {
    contains(*bounds, x, y)
}

fn contains(area: dokka_scene::Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
