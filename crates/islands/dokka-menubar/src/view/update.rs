//! Icono de actualización en la escena: dibujo, hover, punto y tarjeta.
//!
//! El icono solo existe con aviso; la tarjeta solo abierta. El punto naranja
//! sale del tema, como el resto de colores.

use dokka_scene::{Dot, Icon, IconImage, Overlay, Panel, Rect};
use dokka_theme::{menubar as bar_measures, update_card as measures};

use crate::Menubar;

impl Menubar {
    /// Icono de descarga a la izquierda de la fila, solo con aviso.
    pub(crate) fn update_bar_icon(&self, bar_width: f32) -> Option<Icon> {
        let area = self.update_cell(bar_width)?;
        Some(Icon {
            x: area.x + (area.width - measures::BAR_ICON_SIDE) / 2.0,
            y: (bar_measures::HEIGHT - measures::BAR_ICON_SIDE) / 2.0,
            side: measures::BAR_ICON_SIDE,
            image: Some(IconImage::Drawing(std::sync::Arc::clone(&self.update_icon))),
            placeholder: self.theme.menubar.background,
            placeholder_radius: 0.0,
        })
    }

    /// Fondo suave del icono, al pasar o con su tarjeta abierta.
    /// De tamaño cero sin aviso, para no reconstruir capas.
    pub(crate) fn update_hover_panel(&self, bar_width: f32) -> Panel {
        let visible =
            self.update_notice.is_some() && (self.update_hovered || self.update_panel.is_some());
        let bounds = if visible {
            self.update_hover_bounds(bar_width)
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

    /// Punto naranja sobre el icono, solo con aviso.
    pub(crate) fn update_dot(&self, bar_width: f32) -> Option<Dot> {
        let area = self.update_cell(bar_width)?;
        let icon_x = area.x + (area.width - measures::BAR_ICON_SIDE) / 2.0;
        let icon_y = (bar_measures::HEIGHT - measures::BAR_ICON_SIDE) / 2.0;
        Some(Dot {
            x: icon_x + measures::BAR_ICON_SIDE - measures::DOT_DIAMETER + measures::DOT_OVERHANG_X,
            y: icon_y - measures::DOT_OVERHANG_Y,
            diameter: measures::DOT_DIAMETER,
            color: self.theme.tray.update_dot,
        })
    }

    /// Tarjeta de aviso estilo notificación bajo el icono, si está abierta.
    pub(crate) fn update_overlay(&self) -> Option<Overlay> {
        let bounds = self.update_bounds()?;
        let props = self.update_props()?;
        Some(dokka_components::update_card::update_card_panel(
            &self.theme,
            &self.update_card_icons,
            bounds,
            &props,
            self.update_button,
        ))
    }
}

/// Cápsula translúcida como en el resto de la fila.
/// Con tamaño cero, el radio es cero para no superar la mitad del lado.
fn capsule_radius(bounds: Rect) -> f32 {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return 0.0;
    }
    (bounds.width / 2.0).min(bounds.height / 2.0)
}
