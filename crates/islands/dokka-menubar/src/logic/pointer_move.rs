//! Movimiento del ratón sobre la barra y sus paneles.

use super::pointer::hit;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Con el botón abajo (también arrastrando): el nivel sigue al cursor.
    pub fn pointer_moved(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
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
                self.control_reorder(x, y, bar_width, screen_height);
            }
            return None;
        }
        if self.dragging_slider || self.volume_held.is_some() {
            return match self.tray_kind() {
                Some(super::TrayKind::Volume) => self.volume_drag(x),
                Some(super::TrayKind::ControlCenter) if self.dragging_slider => {
                    self.control_drag(x)
                }
                _ => {
                    self.dragging_slider = false;
                    self.volume_held = None;
                    self.volume_swell.release();
                    self.release_control_swells();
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
}
