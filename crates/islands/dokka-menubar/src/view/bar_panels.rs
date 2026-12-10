//! Planos y textos fijos de la franja: icono, resaltados y hora.
//!
//! Siempre presentes (a tamaño cero si no se ven) para no reconstruir capas
//! al pasar el cursor.

use dokka_scene::{Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_theme::{menubar as measures, typography};

use crate::Menubar;

impl Menubar {
    pub(crate) fn mark_icon(&self) -> Icon {
        Icon {
            x: measures::SIDE_PADDING,
            y: (measures::HEIGHT - measures::ICON_SIDE) / 2.0,
            side: measures::ICON_SIDE,
            image: Some(IconImage::Drawing(std::sync::Arc::clone(&self.icon))),
            placeholder: self.theme.menubar.background,
            placeholder_radius: 0.0,
        }
    }

    pub(crate) fn highlight_panel(&self) -> Panel {
        let visible = self.icon_hovered || self.menu.is_some();
        Panel {
            bounds: if visible {
                self.icon_hover_bounds()
            } else {
                Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 0.0,
                }
            },
            corner_radius: measures::HOVER_RADIUS,
            border_width: 0.0,
            tint: self.theme.menubar.hover,
            border: self.theme.menubar.hover,
        }
    }

    pub(crate) fn clock_highlight_panel(&self, bar_width: f32) -> Panel {
        let visible = self.clock_hovered || self.calendar.is_some();
        let bounds = if visible {
            self.clock_hover_bounds(bar_width)
        } else {
            Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            }
        };
        Panel {
            bounds,
            corner_radius: capsule_radius(bounds),
            border_width: 0.0,
            tint: self.theme.menubar.hover,
            border: self.theme.menubar.hover,
        }
    }

    pub(crate) fn bar_texts(&self, bar_width: f32) -> Vec<Text> {
        let mut texts = Vec::new();
        if !self.app_name.is_empty() {
            texts.push(Text {
                x: measures::SIDE_PADDING + measures::ICON_SIDE + measures::ICON_GAP,
                center_y: measures::HEIGHT / 2.0,
                content: self.app_name.clone(),
                size: typography::MENU_SIZE,
                is_bold: true,
                color: self.theme.menubar.text,
                align: TextAlign::Left,
            });
        }
        if let Some(language) = self.tray_language_text(bar_width) {
            texts.push(language);
        }
        if let Some(battery) = self.tray_battery_text(bar_width) {
            texts.push(battery);
        }
        if !self.clock.is_empty() {
            texts.push(Text {
                x: bar_width - measures::SIDE_PADDING - measures::CLOCK_SLOT / 2.0,
                center_y: measures::HEIGHT / 2.0,
                content: self.clock.clone(),
                size: typography::MENU_SIZE,
                is_bold: false,
                color: self.theme.menubar.text,
                align: TextAlign::Center,
            });
        }
        texts
    }
}

/// Cápsula translúcida como en Tahoe: extremos totalmente redondos.
/// Con tamaño cero, el radio es cero para no superar la mitad del lado.
pub(crate) fn capsule_radius(bounds: Rect) -> f32 {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return 0.0;
    }
    (bounds.width / 2.0).min(bounds.height / 2.0)
}
