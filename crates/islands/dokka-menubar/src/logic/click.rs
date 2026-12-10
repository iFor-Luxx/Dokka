//! Qué significa un clic: icono, hora, fila, píldora o cerrar fuera.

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
            self.volume_swell.release();
            self.release_control_swells();
            return None;
        }
        // Arrastrar una app fuera del panel tampoco es un clic.
        if self.volume_held.take().is_some() {
            self.volume_swell.release();
            return None;
        }
        // Silencio a medias soltado fuera: se suelta sin acción y sigue abierto.
        if self.volume_mute.is_pressed() && !self.tray_contains(x, y) {
            self.volume_mute.release();
            self.volume_swell.release();
            return None;
        }
        // Gota pulsada: la suelta decide por su forma dibujada. Sin clic no
        // hay acción (aunque se suelte sobre otro control) y sigue abierto.
        if let Some(decided) = self.control_liquid_release(x, y, bar_width) {
            return decided;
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
        self.volume_held = None;
        match self.tray_kind() {
            Some(super::TrayKind::Volume) if self.tray_contains(x, y) => self.volume_press(x, y),
            Some(super::TrayKind::Volume) if self.volume_menu_open() => {
                let screen = dokka_scene::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 10_000.0,
                    height: 10_000.0,
                };
                if self.volume_menu_bounds(screen).is_some_and(|bounds| {
                    x >= bounds.x
                        && x <= bounds.x + bounds.width
                        && y >= bounds.y
                        && y <= bounds.y + bounds.height
                }) {
                    self.volume_menu_press(x, y, screen.width);
                }
                None
            }
            Some(super::TrayKind::ControlCenter) if self.tray_contains(x, y) => {
                self.control_liquid_press(x, y);
                self.control_press(x, y)
            }
            _ => None,
        }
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
