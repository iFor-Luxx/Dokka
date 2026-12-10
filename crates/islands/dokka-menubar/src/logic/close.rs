//! Cierre del panel de la fila: recoge todo y apaga los resaltados.

use super::hover_open::HoverOpen;
use crate::Menubar;

impl Menubar {
    pub fn close_tray(&mut self) {
        self.tray = None;
        self.hover = HoverOpen::default();
        self.control_dismiss = None;
        self.tray_hovered = None;
        self.volume_hovered = None;
        self.volume_held = None;
        self.volume_menu = None;
        self.volume_swell.release();
        // La lente vuelve sola por fotogramas; se suelta sin cruzar.
        if self.volume_mute.is_pressed() {
            self.volume_mute.release();
        }
        self.release_control_swells();
        self.network_hovered = None;
        self.language_hovered = None;
        self.background_hovered = None;
        self.battery_highlighted = None;
        self.dragging_slider = false;
        self.dragging_brightness = false;
        self.control_motion.reset();
        self.control_idle_ticks = 0;
        self.control_cursor_inside = false;
        self.control_editing = false; // sale del modo editar
    }
}
